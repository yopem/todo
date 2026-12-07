use app::models::{User, Workspace, new_id};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn task_activity_logs_planner_actions_and_respects_permanent_delete(app: Application) -> laravel::Result<()> {
    let workspace = create!(Workspace {
        id: new_id(),
        name: "Task activity"
    })
    .await?;
    let base = format!("/workspaces/{}", workspace.id);
    app.post(format!("{base}/tasks"))
        .json(json!({"title": "Original task"}))
        .await
        .assert_redirect();
    let response = app.get(&base).await;
    let page = response.assert_inertia();
    let task = page.page().props["tasks"][0]["id"].as_str().unwrap();
    let path = format!("{base}/tasks/{task}");
    for payload in [
        json!({"title": "Edited task"}),
        json!({"completed": true}),
        json!({"completed": false}),
    ] {
        app.patch(&path).json(payload).await.assert_redirect();
    }
    app.patch(&path).json(json!({"title": ""})).await.assert_status(422);
    app.delete(&path).await.assert_redirect();
    app.delete(format!("{path}/trash")).await.assert_redirect();

    let response = app.get(format!("{base}/activity")).await;
    let page = response.assert_inertia();
    let events = page.page().props["events"].as_array().unwrap();
    let actions: Vec<_> = events.iter().map(|event| event["action"].as_str().unwrap()).collect();
    assert_eq!(
        actions,
        ["restored", "trashed", "reopened", "completed", "updated", "created"]
    );
    assert!(
        events
            .iter()
            .all(|event| event["taskTitle"] == "Edited task" && event["actorName"].is_null())
    );
    app.delete(&path).await.assert_redirect();
    app.delete(format!("{path}/permanent")).await.assert_redirect();
    let response = app.get(format!("{base}/activity")).await;
    assert_eq!(response.assert_inertia().page().props["events"], json!([]));
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn task_activity_is_private_to_workspace_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Private activity", &owner.id).await?;
    let other = Workspace::create_with_owner("Other activity", &outsider.id).await?;
    let base = format!("/workspaces/{}", workspace.id);
    let activity = format!("{base}/activity");
    app.post(format!("{base}/members"))
        .acting_as(&owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
    app.post(format!("{base}/tasks"))
        .acting_as(&member)
        .json(json!({"title": "Member task"}))
        .await
        .assert_redirect();
    app.get(&activity).await.assert_redirect_to("/auth/login");
    app.get(&activity).acting_as(&outsider).await.assert_not_found();
    let response = app.get(&activity).acting_as(&owner).await;
    let page = response.assert_inertia();
    let events = page.page().props["events"].as_array().unwrap();
    assert_eq!(events.len(), 1);
    assert_eq!(events[0]["taskTitle"], "Member task");
    assert_eq!(events[0]["actorName"], member.name);
    assert!(events[0].get("actorEmail").is_none());
    app.get(&activity).acting_as(&member).await.assert_ok();
    let response = app
        .get(format!("/workspaces/{}/activity", other.id))
        .acting_as(&outsider)
        .await;
    assert_eq!(response.assert_inertia().page().props["events"], json!([]));
    app.delete(format!("{base}/members/{}", member.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_no_content();
    let response = app.get(&activity).acting_as(&owner).await;
    assert!(response.assert_inertia().page().props["events"][0]["actorName"].is_null());
    Ok(())
}
