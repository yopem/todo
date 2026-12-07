use app::models::{User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test]
async fn calendar_feed_tracks_open_dated_tasks(app: Application) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    let path = format!("/workspaces/{}", workspace.id);
    let feed = app.get(format!("{path}/calendar.ics")).acting_as(&user).await;
    feed.assert_ok()
        .assert_header("content-type", "text/calendar; charset=utf-8")
        .assert_header("cache-control", "private, no-store")
        .assert_header("x-robots-tag", "noindex");
    assert!(!feed.text().contains("BEGIN:VEVENT"));

    let long_title = "é".repeat(45);
    for task in [
        json!({"title": "Timed", "due_date": "2030-01-02", "due_time": "09:15", "duration_minutes": 45, "description": "Comma, semi; slash\\\r\nBEGIN:VEVENT"}),
        json!({"title": "No duration", "due_date": "2030-01-02", "due_time": "11:00"}),
        json!({"title": long_title, "due_date": "2030-01-03"}),
        json!({"title": "Unscheduled"}),
        json!({"title": "Finished", "due_date": "2030-01-04", "completed": true}),
    ] {
        app.post(format!("{path}/tasks"))
            .acting_as(&user)
            .json(task)
            .await
            .assert_redirect_to(&path);
    }

    let feed = app.get(format!("{path}/calendar.ics")).acting_as(&user).await;
    feed.assert_ok();
    let raw = feed.text();
    assert!(raw.ends_with("END:VCALENDAR\r\n"));
    assert!(raw.split("\r\n").all(|line| line.len() <= 75));
    let text = raw.replace("\r\n ", "");
    assert_eq!(text.matches("\r\nBEGIN:VEVENT\r\n").count(), 3);
    assert_eq!(text.matches("\r\nDURATION:").count(), 1);
    assert!(text.contains("DTSTART:20300102T091500\r\nDURATION:PT45M\r\n"));
    assert!(text.contains("DTSTART:20300102T110000\r\n"));
    assert!(!text.contains("\r\nDTEND"));
    assert!(text.contains("DTSTART;VALUE=DATE:20300103\r\n"));
    assert!(text.contains(&format!("SUMMARY:{long_title}\r\n")));
    assert!(text.contains(r"DESCRIPTION:Comma\, semi\; slash\\\nBEGIN:VEVENT"));
    assert!(!text.contains("Unscheduled"));
    assert!(!text.contains("Finished"));

    let workspace = app.get(&path).acting_as(&user).await;
    let page = workspace.assert_inertia();
    let task = page.page().props["tasks"][0]["id"].as_str().unwrap();
    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"due_date": "2030-01-08"}))
        .await
        .assert_redirect_to(&path);
    let changed = app.get(format!("{path}/calendar.ics")).acting_as(&user).await;
    assert!(changed.text().contains(&format!("UID:task-{task}@todo.local\r\n")));
    assert!(changed.text().contains("DTSTART:20300108T091500\r\nDURATION:PT45M\r\n"));
    assert!(!changed.text().contains("20300102T091500"));

    app.patch(format!("{path}/tasks/{task}"))
        .acting_as(&user)
        .json(json!({"due_time": null}))
        .await
        .assert_redirect_to(&path);
    let cleared = app.get(format!("{path}/calendar.ics")).acting_as(&user).await;
    assert!(cleared.text().contains("DTSTART;VALUE=DATE:20300108\r\n"));
    assert!(!cleared.text().contains("\r\nDURATION:"));
}
