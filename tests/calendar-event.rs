use app::calendar_event::{CalendarEvent, EventError, decode, encode};

fn resource(event: &str) -> String {
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Fixture//EN\r\nCALSCALE:GREGORIAN\r\nBEGIN:VEVENT\r\nUID:task-12@example.test\r\nDTSTAMP:20300201T000000Z\r\nSUMMARY:Plan\\, then review\\; draft\\\\final\r\n{event}END:VEVENT\r\nEND:VCALENDAR\r\n"
    )
}

#[test]
fn round_trips_todo_fields_without_breaking_content_lines() {
    let stamp = "2030-02-01T00:00:00Z".parse().unwrap();
    let mut event = CalendarEvent {
        uid: "task-12@example.test".into(),
        summary: format!("Plan, then review; draft\\final {}", "a💡é".repeat(35)),
        description: Some("Line one\nATTENDEE:mailto:elsewhere@example.test".into()),
        due_date: "2030-02-02".into(),
        due_time: Some("23:45".into()),
        duration_minutes: Some(45),
    };
    let encoded = encode(&event, stamp).unwrap();
    let lines: Vec<_> = encoded.split_terminator("\r\n").collect();
    assert!(
        lines
            .iter()
            .all(|line| line.len() <= 75 && !line.contains(['\r', '\n']))
    );
    assert!(lines.iter().any(|line| line.starts_with(' ')));
    assert!(encoded.ends_with("END:VCALENDAR\r\n"));
    assert!(encoded.contains("DTSTART:20300202T234500\r\nDURATION:PT45M\r\n"));
    assert!(encoded.contains("DTSTAMP:20300201T000000Z\r\n"));
    assert!(encoded.contains(r"Plan\, then review\; draft\\final"));
    assert!(encoded.contains(r"Line one\nATTENDEE:mailto:"));
    assert_eq!(decode(&encoded).unwrap(), event);

    event.due_time = None;
    event.duration_minutes = None;
    event.description = None;
    let encoded = encode(&event, stamp).unwrap();
    assert!(encoded.contains("DTSTART;VALUE=DATE:20300202\r\n"));
    assert!(!encoded.contains("DURATION:"));
    assert_eq!(decode(&encoded).unwrap(), event);

    event.duration_minutes = Some(5);
    assert!(encode(&event, stamp).is_err());
    event.duration_minutes = None;
    event.uid.push_str("\r\nUID:another");
    assert!(encode(&event, stamp).is_err());
}

#[test]
fn reads_equivalent_schedules_and_unfolds_text() {
    let event = decode(&resource(concat!(
        "dtstart;value=date-time:20300202T234500\r\n",
        "dtend:20300203T001500\r\n",
        "description:One\\N\r\n\tTwo: é\r\n"
    )))
    .unwrap();
    assert_eq!(event.uid, "task-12@example.test");
    assert_eq!(event.summary, "Plan, then review; draft\\final");
    assert_eq!(event.description.as_deref(), Some("One\nTwo: é"));
    assert_eq!(event.due_date, "2030-02-02");
    assert_eq!(event.due_time.as_deref(), Some("23:45"));
    assert_eq!(event.duration_minutes, Some(30));

    for (end, minutes) in [
        ("", None),
        ("DURATION:+PT1H15M60S\r\n", Some(76)),
        ("DURATION:P1D\r\n", Some(1440)),
    ] {
        let input = resource(&format!("DTSTART:20300202T234500\r\n{end}"));
        assert_eq!(decode(&input.replace("\r\n", "\n")).unwrap().duration_minutes, minutes);
    }
    for end in ["", "DTEND;VALUE=DATE:20300301\r\n", "DURATION:P1D\r\n"] {
        let event = decode(&resource(&format!("DTSTART;VALUE=DATE:20300228\r\n{end}"))).unwrap();
        assert_eq!(event.due_date, "2030-02-28");
        assert_eq!(event.due_time, None);
        assert_eq!(event.duration_minutes, None);
    }
}

#[test]
fn refuses_remote_data_todo_cannot_preserve() {
    for lines in [
        "DTSTART;TZID=America/New_York:20300202T090000\r\n",
        "DTSTART:20300202T090000Z\r\n",
        "DTSTART:20300202T090001\r\n",
        "DTSTART:20300202T090000\r\nDTEND:20300202T100000Z\r\n",
        "DTSTART:20300202T090000\r\nDTEND;TZID=UTC:20300202T100000\r\n",
        "DTSTART:20300202T090000\r\nDURATION:PT90S\r\n",
        "DTSTART:20300202T090000\r\nDURATION:PT1441M\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nDTEND;VALUE=DATE:20300204\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nDTEND:20300203T000000\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nDURATION:PT24H\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nRRULE:FREQ=DAILY\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nRECURRENCE-ID;VALUE=DATE:20300202\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nX-EXTRA:keep this\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nATTENDEE:mailto:guest@example.test\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nDESCRIPTION;ALTREP=\"https://example.test/a\":Read this\r\n",
        "DTSTART;VALUE=DATE:20300202\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nEND:VALARM\r\n",
    ] {
        assert!(
            matches!(decode(&resource(lines)), Err(EventError::Unsupported(_))),
            "{lines}"
        );
    }
    let input = resource("DTSTART;VALUE=DATE:20300202\r\n");
    for additional in ["METHOD:PUBLISH\r\n", "BEGIN:VTIMEZONE\r\nEND:VTIMEZONE\r\n"] {
        let input = input.replace("BEGIN:VEVENT", &format!("{additional}BEGIN:VEVENT"));
        assert!(matches!(decode(&input), Err(EventError::Unsupported(_))));
    }
    let two = input.replace("END:VCALENDAR", "BEGIN:VEVENT\r\nEND:VEVENT\r\nEND:VCALENDAR");
    assert!(matches!(decode(&two), Err(EventError::Unsupported(_))));
    let without_summary = input
        .lines()
        .filter(|line| !line.starts_with("SUMMARY:"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(matches!(decode(&without_summary), Err(EventError::Unsupported(_))));
}

#[test]
fn rejects_malformed_ambiguous_or_oversized_resources() {
    for lines in [
        "",
        "DTSTART;VALUE=DATE:20300229\r\n",
        "DTSTART;VALUE=DATE:２０３０\r\n",
        "DTSTART:20300202T246000\r\n",
        "DTSTART:20300202T090000\r\nDTEND:20300202T090000\r\n",
        "DTSTART:20300202T090000\r\nDTEND:20300202T100000\r\nDURATION:PT60M\r\n",
        "DTSTART:20300202T090000\r\nDURATION:PT15M1H\r\n",
        "DTSTART:20300202T090000\r\nDURATION:PT0M\r\n",
        "DTSTART:20300202T090000\r\nDURATION:PT99999999999999999999999H\r\n",
        "DTSTART:20300202T090000\r\nsummary:Duplicate\r\n",
        "DTSTART:20300202T090000\r\nUID:another\r\n",
        "DTSTART:20300202T090000\r\nDTSTAMP:20300201T000000Z\r\n",
        "DTSTART:20300202T090000\r\nDESCRIPTION:bad\\q\r\n",
        "DTSTART:20300202T090000\r\nDESCRIPTION:bad\0text\r\n",
        "DTSTART;VALUE=DATE;VALUE=DATE:20300202\r\n",
    ] {
        assert!(decode(&resource(lines)).is_err(), "{lines}");
    }
    let valid = resource("DTSTART;VALUE=DATE:20300202\r\n");
    assert!(decode(&format!(" {valid}")).is_err());
    assert!(decode(&format!("{valid}{valid}")).is_err());
    assert!(decode(&valid.replace("END:VEVENT\r\n", "")).is_err());
    assert!(decode(&valid.replace("VERSION:2.0\r\n", "VERSION:2.0\r\nversion:2.0\r\n")).is_err());
    assert!(matches!(
        decode(&"x".repeat(1024 * 1024 + 1)),
        Err(EventError::TooLarge)
    ));
    let mut event = decode(&valid).unwrap();
    event.summary = "x".repeat(1024 * 1024 + 1);
    assert!(matches!(
        encode(&event, "2030-02-01T00:00:00Z".parse().unwrap()),
        Err(EventError::TooLarge)
    ));
}
