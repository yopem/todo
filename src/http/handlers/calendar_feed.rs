use laravel::prelude::*;
use laravel::time::Dates;

use super::workspace::read_workspace;
use crate::models::{Project, Task, User};
use laravel::{auth::Auth, db};

pub async fn show(auth: Auth<User>, Params(workspace_id): Params<String>) -> laravel::Result<Response> {
    let tasks = db::transaction(async |_| {
        let (_, member) = read_workspace(&workspace_id, &auth).await?;
        Task::query()
            .filter(Task::active_in_workspace(&workspace_id) & Task::completed.eq(false) & Task::due_date.is_not_null())
            .filter(Project::visible_by("project_id", member.as_ref()))
            .order_by(Task::due_date.asc())
            .order_by(Task::id.asc())
            .get()
            .await
    })
    .await?;
    let stamp = laravel::now().format("%Y%m%dT%H%M%SZ");
    let mut calendar =
        String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Todo//Task Calendar//EN\r\nCALSCALE:GREGORIAN\r\n");

    for task in tasks {
        let Some(date) = task.due_date else { continue };
        let date = date.replace('-', "");
        calendar.push_str("BEGIN:VEVENT\r\n");
        line(&mut calendar, "UID", &format!("task-{}@todo.local", task.id));
        line(&mut calendar, "DTSTAMP", &stamp);
        if let Some(time) = task.due_time {
            line(&mut calendar, "DTSTART", &format!("{date}T{}00", time.replace(':', "")));
            if let Some(minutes) = task.duration_minutes {
                line(&mut calendar, "DURATION", &format!("PT{minutes}M"));
            }
        } else {
            line(&mut calendar, "DTSTART;VALUE=DATE", &date);
        }
        line(&mut calendar, "SUMMARY", &text(&task.title));
        if let Some(description) = task.description {
            line(&mut calendar, "DESCRIPTION", &text(&description));
        }
        calendar.push_str("END:VEVENT\r\n");
    }
    calendar.push_str("END:VCALENDAR\r\n");

    Ok(calendar
        .with_header("content-type", "text/calendar; charset=utf-8")
        .with_header("cache-control", "private, no-store")
        .with_header("x-robots-tag", "noindex")
        .into_response())
}

fn text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(',', "\\,")
        .replace(';', "\\;")
        .replace("\r\n", "\\n")
        .replace(['\r', '\n'], "\\n")
        .chars()
        .filter(|character| *character == '\t' || !character.is_ascii_control())
        .collect()
}

fn line(calendar: &mut String, key: &str, value: &str) {
    calendar.push_str(key);
    calendar.push(':');
    let mut bytes = key.len() + 1;
    for character in value.chars() {
        let width = character.len_utf8();
        if bytes + width > 75 {
            calendar.push_str("\r\n ");
            bytes = 1;
        }
        calendar.push(character);
        bytes += width;
    }
    calendar.push_str("\r\n");
}
