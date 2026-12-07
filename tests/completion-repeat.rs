use app::models::{Workspace, new_id};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

#[laravel::test]
async fn completion_repeat_uses_the_local_completion_day_once(app: Application) -> laravel::Result<()> {
    app.travel_to("2030-02-02T00:30:00Z".parse::<Timestamp>().unwrap());
    let workspace = create!(Workspace {
        id: new_id(),
        name: "Repeats"
    })
    .await?;
    let root = format!("/workspaces/{}", workspace.id);
    let tasks = format!("{root}/tasks");
    app.post(&tasks)
        .json(json!({"title": "Repeat from finish", "due_date": "2029-12-01", "recurrence": "weekly", "repeat_from_completion": true}))
        .await
        .assert_redirect_to(&root);

    let response = app.get(&root).await;
    let inertia = response.assert_inertia();
    let id = inertia.page().props["tasks"][0]["id"].as_str().unwrap();
    let path = format!("{tasks}/{id}");
    app.patch(&path)
        .json(json!({"completed": true, "completion_time_zone": "Invalid/Zone"}))
        .await
        .assert_status(422);
    app.assert_database_has("tasks", json!({"id": id, "completed": false}))
        .await;

    app.patch(&path)
        .json(json!({"completed": true, "completion_time_zone": "America/Los_Angeles"}))
        .await
        .assert_redirect_to(&root);
    app.assert_database_has("tasks", json!({"title": "Repeat from finish", "due_date": "2030-02-08", "completed": false, "repeat_from_completion": true})).await;
    for completed in [false, true] {
        app.patch(&path)
            .json(json!({"completed": completed}))
            .await
            .assert_redirect_to(&root);
    }
    app.assert_database_count("tasks", 2).await;
    app.patch(&path)
        .json(json!({"recurrence": null}))
        .await
        .assert_redirect_to(&root);
    app.assert_database_has(
        "tasks",
        json!({"id": id, "recurrence": null, "repeat_from_completion": false}),
    )
    .await;
    Ok(())
}

#[laravel::test]
async fn completion_repeat_requires_recurrence_and_defaults_to_utc(app: Application) -> laravel::Result<()> {
    app.travel_to("2030-02-02T00:30:00Z".parse::<Timestamp>().unwrap());
    let workspace = create!(Workspace {
        id: new_id(),
        name: "Repeats"
    })
    .await?;
    let root = format!("/workspaces/{}", workspace.id);
    let tasks = format!("{root}/tasks");
    app.post(&tasks)
        .json(json!({"title": "Not repeating", "repeat_from_completion": true}))
        .await
        .assert_status(422);
    app.post(&tasks)
        .json(json!({"title": "UTC repeat", "due_date": "2029-12-01", "recurrence": "daily", "repeat_from_completion": true}))
        .await
        .assert_redirect_to(&root);
    let response = app.get(&root).await;
    let inertia = response.assert_inertia();
    let id = inertia.page().props["tasks"][0]["id"].as_str().unwrap();
    app.patch(format!("{tasks}/{id}"))
        .json(json!({"completed": true}))
        .await
        .assert_redirect_to(&root);
    app.assert_database_has(
        "tasks",
        json!({"title": "UTC repeat", "due_date": "2030-02-03", "completed": false}),
    )
    .await;
    Ok(())
}
