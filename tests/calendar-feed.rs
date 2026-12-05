use laravel::testing::prelude::*;

#[laravel::test]
async fn calendar_feed_tracks_open_dated_tasks(app: Application) {
    let feed = app.get("/calendar.ics").await;
    feed.assert_ok()
        .assert_header("content-type", "text/calendar; charset=utf-8")
        .assert_header("cache-control", "private, no-cache")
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
        app.post("/tasks").json(task).await.assert_redirect_to("/");
    }

    let feed = app.get("/calendar.ics").await;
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

    let workspace = app.get("/").await;
    let page = workspace.assert_inertia();
    let task = page.page().props["tasks"][0]["id"].as_i64().unwrap();
    app.patch(format!("/tasks/{task}"))
        .json(json!({"due_date": "2030-01-08"}))
        .await
        .assert_redirect_to("/");
    let changed = app.get("/calendar.ics").await;
    assert!(changed.text().contains(&format!("UID:task-{task}@todo.local\r\n")));
    assert!(changed.text().contains("DTSTART:20300108T091500\r\nDURATION:PT45M\r\n"));
    assert!(!changed.text().contains("20300102T091500"));

    app.patch(format!("/tasks/{task}"))
        .json(json!({"due_time": null}))
        .await
        .assert_redirect_to("/");
    let cleared = app.get("/calendar.ics").await;
    assert!(cleared.text().contains("DTSTART;VALUE=DATE:20300108\r\n"));
    assert!(!cleared.text().contains("\r\nDURATION:"));
}
