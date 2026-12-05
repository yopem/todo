use std::collections::HashMap;

use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime, Time};

const MAX_BYTES: usize = 1024 * 1024;
const MAX_MINUTES: i32 = 1440;
const DAY_SECONDS: i64 = 86_400;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarEvent {
    pub uid: String,
    pub summary: String,
    pub description: Option<String>,
    pub due_date: String,
    pub due_time: Option<String>,
    pub duration_minutes: Option<i32>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum EventError {
    #[error("unsupported calendar event: {0}")]
    Unsupported(&'static str),
    #[error("invalid calendar event: {0}")]
    Invalid(&'static str),
    #[error("calendar event exceeds the size limit")]
    TooLarge,
}

/// Read the supported Todo fields. PRODID and DTSTAMP are not Todo fields.
/// If this function returns an error, do not overwrite the resource.
pub fn decode(input: &str) -> Result<CalendarEvent, EventError> {
    if input.len() > MAX_BYTES {
        return Err(EventError::TooLarge);
    }
    let mut physical = input.lines().peekable();
    let mut lines = std::iter::from_fn(|| {
        let mut line = physical.next()?.to_owned();
        while let Some(continuation) = physical.next_if(|line| line.starts_with([' ', '\t'])) {
            line.push_str(&continuation[1..]);
        }
        Some(line)
    });
    if !lines
        .next()
        .is_some_and(|line| line.eq_ignore_ascii_case("BEGIN:VCALENDAR"))
    {
        return Err(EventError::Invalid("expected BEGIN:VCALENDAR"));
    }
    let calendar = properties(&mut lines, "BEGIN:VEVENT", &["VERSION", "PRODID", "CALSCALE"])?;
    if required(&calendar, "VERSION")? != "2.0"
        || calendar
            .get("CALSCALE")
            .is_some_and(|(_, value)| !value.eq_ignore_ascii_case("GREGORIAN"))
    {
        return Err(EventError::Unsupported("calendar version or scale"));
    }
    if read_text(required(&calendar, "PRODID")?)?.trim().is_empty() {
        return Err(EventError::Invalid("empty PRODID"));
    }
    let event = properties(
        &mut lines,
        "END:VEVENT",
        &[
            "UID",
            "DTSTAMP",
            "DTSTART",
            "DTEND",
            "DURATION",
            "SUMMARY",
            "DESCRIPTION",
        ],
    )?;
    match lines.next() {
        Some(line) if line.eq_ignore_ascii_case("END:VCALENDAR") && lines.next().is_none() => {}
        Some(line)
            if line
                .get(..6)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case("BEGIN:")) =>
        {
            return Err(EventError::Unsupported("additional calendar component"));
        }
        _ => return Err(EventError::Invalid("expected one calendar resource")),
    }

    validate_stamp(required(&event, "DTSTAMP")?)?;
    let uid = read_text(required(&event, "UID")?)?;
    let (_, summary) = event.get("SUMMARY").ok_or(EventError::Unsupported("missing summary"))?;
    let summary = read_text(summary)?;
    validate_identity(&uid, &summary)?;
    let description = event
        .get("DESCRIPTION")
        .map(|(_, value)| read_text(value))
        .transpose()?;
    let (parameters, start) = event.get("DTSTART").ok_or(EventError::Invalid("missing DTSTART"))?;
    let (date, time) = schedule(parameters, start)?;
    let duration_minutes = event_duration(&event, date, time)?;
    Ok(CalendarEvent {
        uid,
        summary,
        description,
        due_date: date.to_string(),
        due_time: time.map(|time| time.strftime("%H:%M").to_string()),
        duration_minutes,
    })
}

/// Write one VEVENT. Use `stamp` for the UTC DTSTAMP, not for the event schedule.
pub fn encode(event: &CalendarEvent, stamp: Timestamp) -> Result<String, EventError> {
    let text_bytes = event.uid.len().saturating_add(event.summary.len());
    if text_bytes.saturating_add(event.description.as_ref().map_or(0, String::len)) > MAX_BYTES {
        return Err(EventError::TooLarge);
    }
    validate_identity(&event.uid, &event.summary)?;
    let date: Date = event
        .due_date
        .parse()
        .map_err(|_| EventError::Invalid("invalid due date"))?;
    if date.to_string() != event.due_date || date.year() < 1 {
        return Err(EventError::Invalid("expected YYYY-MM-DD"));
    }
    let time = event
        .due_time
        .as_deref()
        .map(|value| {
            let time = Time::strptime("%H:%M", value).map_err(|_| EventError::Invalid("invalid due time"))?;
            if time.strftime("%H:%M").to_string() != value {
                return Err(EventError::Invalid("expected HH:MM"));
            }
            Ok(time)
        })
        .transpose()?;
    if event
        .duration_minutes
        .is_some_and(|minutes| time.is_none() || !(1..=MAX_MINUTES).contains(&minutes))
    {
        return Err(EventError::Invalid("duration needs a timed event and 1–1440 minutes"));
    }
    let stamp = stamp.strftime("%Y%m%dT%H%M%SZ").to_string();
    validate_stamp(&stamp)?;

    let mut output = String::from(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Todo//CalDAV Sync//EN\r\nCALSCALE:GREGORIAN\r\nBEGIN:VEVENT\r\n",
    );
    write_line(&mut output, "UID", &escape_text(&event.uid)?);
    write_line(&mut output, "DTSTAMP", &stamp);
    let date = date.strftime("%Y%m%d");
    if let Some(time) = time {
        write_line(&mut output, "DTSTART", &format!("{date}T{}", time.strftime("%H%M%S")));
    } else {
        write_line(&mut output, "DTSTART;VALUE=DATE", &date.to_string());
    }
    if let Some(minutes) = event.duration_minutes {
        write_line(&mut output, "DURATION", &format!("PT{minutes}M"));
    }
    write_line(&mut output, "SUMMARY", &escape_text(&event.summary)?);
    if let Some(description) = &event.description {
        write_line(&mut output, "DESCRIPTION", &escape_text(description)?);
    }
    output.push_str("END:VEVENT\r\nEND:VCALENDAR\r\n");
    if output.len() > MAX_BYTES {
        return Err(EventError::TooLarge);
    }
    Ok(output)
}

type Properties = HashMap<String, (String, String)>;

fn properties(
    lines: &mut impl Iterator<Item = String>,
    boundary: &str,
    allowed: &[&str],
) -> Result<Properties, EventError> {
    let mut properties = HashMap::new();
    for line in lines {
        if line.eq_ignore_ascii_case(boundary) {
            return Ok(properties);
        }
        if line.chars().any(|ch| ch.is_control() && ch != '\t') {
            return Err(EventError::Invalid("control character in content line"));
        }
        let (head, value) = line
            .split_once(':')
            .ok_or(EventError::Invalid("expected a content line"))?;
        let (key, parameters) = head.split_once(';').unwrap_or((head, ""));
        let key = key.to_ascii_uppercase();
        if matches!(key.as_str(), "BEGIN" | "END") {
            return Err(if key == "BEGIN" {
                EventError::Unsupported("additional or non-VEVENT component")
            } else {
                EventError::Invalid("unexpected component end")
            });
        }
        if !allowed.contains(&key.as_str()) {
            return Err(EventError::Unsupported("property outside the supported subset"));
        }
        let parameters = parameters.to_ascii_uppercase();
        if head.contains(';')
            && !matches!(
                (key.as_str(), parameters.as_str()),
                ("DTSTART" | "DTEND", "VALUE=DATE" | "VALUE=DATE-TIME")
                    | ("UID" | "SUMMARY" | "DESCRIPTION", "VALUE=TEXT")
                    | ("DURATION", "VALUE=DURATION")
            )
        {
            return Err(EventError::Unsupported("property parameters, including TZID"));
        }
        if properties.insert(key, (parameters, value.into())).is_some() {
            return Err(EventError::Invalid("duplicate property"));
        }
    }
    Err(EventError::Invalid("unclosed component"))
}

fn required<'a>(properties: &'a Properties, key: &'static str) -> Result<&'a str, EventError> {
    properties
        .get(key)
        .map(|(_, value)| value.as_str())
        .ok_or(EventError::Invalid(key))
}

fn validate_identity(uid: &str, summary: &str) -> Result<(), EventError> {
    if uid.trim().is_empty() || uid.chars().any(char::is_control) {
        return Err(EventError::Unsupported("empty UID or control character in UID"));
    }
    if summary.trim().is_empty() {
        return Err(EventError::Unsupported("empty summary"));
    }
    Ok(())
}

fn validate_stamp(value: &str) -> Result<(), EventError> {
    let value = value
        .strip_suffix('Z')
        .ok_or(EventError::Invalid("DTSTAMP must use UTC"))?;
    date_time(value)?;
    Ok(())
}

fn schedule(parameters: &str, value: &str) -> Result<(Date, Option<Time>), EventError> {
    if parameters == "VALUE=DATE" {
        return Ok((calendar_date(value)?, None));
    }
    if value.ends_with(['Z', 'z']) || value.contains(['+', '-']) {
        return Err(EventError::Unsupported("DTSTART and DTEND must use floating time"));
    }
    let (date, time) = date_time(value)?;
    if time.second() != 0 {
        return Err(EventError::Unsupported("schedule must use whole minutes"));
    }
    Ok((date, Some(time)))
}

fn calendar_date(value: &str) -> Result<Date, EventError> {
    if value.len() != 8 || !value.bytes().all(|byte| byte.is_ascii_digit()) || value.starts_with("0000") {
        return Err(EventError::Invalid("expected calendar date YYYYMMDD"));
    }
    Date::strptime("%Y%m%d", value).map_err(|_| EventError::Invalid("invalid calendar date"))
}

fn date_time(value: &str) -> Result<(Date, Time), EventError> {
    let (date, time) = value
        .split_once('T')
        .ok_or(EventError::Invalid("expected calendar date-time"))?;
    if time.len() != 6 || !time.bytes().all(|byte| byte.is_ascii_digit()) || time.ends_with("60") {
        return Err(EventError::Invalid("expected time HHMMSS without leap seconds"));
    }
    let time = Time::strptime("%H%M%S", time).map_err(|_| EventError::Invalid("invalid calendar time"))?;
    Ok((calendar_date(date)?, time))
}

fn event_duration(event: &Properties, date: Date, time: Option<Time>) -> Result<Option<i32>, EventError> {
    let seconds = match (event.get("DTEND"), event.get("DURATION")) {
        (Some(_), Some(_)) => return Err(EventError::Invalid("DTEND and DURATION cannot coexist")),
        (Some((parameters, end)), None) => {
            let (end_date, end_time) = schedule(parameters, end)?;
            match (time, end_time) {
                (None, None) => date.duration_until(end_date).as_secs(),
                (Some(start), Some(end)) => DateTime::from_parts(date, start)
                    .duration_until(DateTime::from_parts(end_date, end))
                    .as_secs(),
                _ => {
                    return Err(EventError::Unsupported(
                        "DTSTART and DTEND must use the same value type",
                    ));
                }
            }
        }
        (None, Some((_, value))) => duration_seconds(value, time.is_none())?,
        (None, None) => return Ok(None),
    };
    if seconds <= 0 {
        return Err(EventError::Invalid("event end must follow its start"));
    }
    if time.is_none() && seconds == DAY_SECONDS {
        return Ok(None);
    }
    if time.is_none() || seconds > i64::from(MAX_MINUTES) * 60 || seconds % 60 != 0 {
        return Err(EventError::Unsupported("duration outside Todo's schedule range"));
    }
    Ok(Some((seconds / 60) as i32))
}

fn duration_seconds(value: &str, all_day: bool) -> Result<i64, EventError> {
    let invalid = EventError::Invalid("invalid positive DURATION");
    let value = value
        .strip_prefix('+')
        .unwrap_or(value)
        .strip_prefix('P')
        .ok_or(invalid)?;
    let (date, time) = value
        .split_once('T')
        .map_or((value, None), |(date, time)| (date, Some(time)));
    let mut total = 0_i64;
    if !date.is_empty() {
        let (number, unit) = duration_part(date)?;
        let multiplier = match unit {
            "D" => DAY_SECONDS,
            "W" if time.is_none() => 7 * DAY_SECONDS,
            _ => return Err(EventError::Invalid("invalid DURATION date unit")),
        };
        total = number
            .checked_mul(multiplier)
            .ok_or(EventError::Unsupported("DURATION too long"))?;
    }
    if let Some(mut time) = time {
        if all_day {
            return Err(EventError::Unsupported("all-day DURATION must use days or weeks"));
        }
        if time.is_empty() {
            return Err(EventError::Invalid("empty DURATION time"));
        }
        let mut previous = i64::MAX;
        while !time.is_empty() {
            let (number, unit) = duration_part(time)?;
            let (symbol, rest) = unit
                .split_at_checked(1)
                .ok_or(EventError::Invalid("missing DURATION unit"))?;
            let multiplier = match symbol {
                "H" => 3600,
                "M" => 60,
                "S" => 1,
                _ => return Err(EventError::Invalid("invalid DURATION time unit")),
            };
            if multiplier >= previous {
                return Err(EventError::Invalid("duplicate or unordered DURATION units"));
            }
            total = number
                .checked_mul(multiplier)
                .and_then(|seconds| total.checked_add(seconds))
                .ok_or(EventError::Unsupported("DURATION too long"))?;
            previous = multiplier;
            time = rest;
        }
    }
    Ok(total)
}

fn duration_part(value: &str) -> Result<(i64, &str), EventError> {
    let (number, rest) = value.split_at(value.bytes().take_while(u8::is_ascii_digit).count());
    let number = number
        .parse()
        .map_err(|_| EventError::Invalid("invalid DURATION number"))?;
    Ok((number, rest))
}

fn read_text(value: &str) -> Result<String, EventError> {
    let mut text = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(ch) = chars.next() {
        text.push(match ch {
            '\\' => match chars.next() {
                Some('n' | 'N') => '\n',
                Some(escaped @ ('\\' | ',' | ';')) => escaped,
                _ => return Err(EventError::Invalid("invalid TEXT escape")),
            },
            ',' | ';' => return Err(EventError::Invalid("unescaped TEXT separator")),
            ch => ch,
        });
    }
    Ok(text)
}

fn escape_text(value: &str) -> Result<String, EventError> {
    let mut text = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\r' | '\n' => {
                if ch == '\r' {
                    chars.next_if_eq(&'\n');
                }
                text.push_str("\\n");
            }
            '\\' | ',' | ';' => {
                text.push('\\');
                text.push(ch);
            }
            ch if ch.is_control() && ch != '\t' => return Err(EventError::Invalid("control character in TEXT")),
            ch => text.push(ch),
        }
    }
    Ok(text)
}

fn write_line(output: &mut String, key: &str, value: &str) {
    output.push_str(key);
    output.push(':');
    let mut bytes = key.len() + 1;
    for character in value.chars() {
        let width = character.len_utf8();
        if bytes + width > 75 {
            output.push_str("\r\n ");
            bytes = 1;
        }
        output.push(character);
        bytes += width;
    }
    output.push_str("\r\n");
}
