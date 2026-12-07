use app::models::{User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn task_assignment_is_scoped_and_cleared_when_membership_ends(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Shared tasks", &owner.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let tasks = format!("{path}/tasks");

    app.post(format!("{path}/members"))
        .acting_as(&owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
    app.post(&tasks)
        .acting_as(&outsider)
        .json(json!({"title": "Outsider write", "assignee_id": owner.id}))
        .await
        .assert_not_found();
    app.post(&tasks)
        .acting_as(&member)
        .json(json!({"title": "Invalid assignee", "assignee_id": outsider.id}))
        .await
        .assert_status(422);
    app.post(&tasks)
        .acting_as(&member)
        .json(
            json!({"title": "Shared task", "assignee_id": member.id, "due_date": "2030-05-01", "recurrence": "weekly"}),
        )
        .await
        .assert_redirect_to(&path);

    let response = app.get(&path).acting_as(&member).await;
    let inertia = response.assert_inertia();
    let props = &inertia.page().props;
    let task = &props["tasks"][0];
    assert_eq!(task["assignee_id"], member.id);
    let task_id = task["id"].as_str().unwrap();
    let task_path = format!("{tasks}/{task_id}");
    let assignees = props["assignees"].as_array().unwrap();
    assert_eq!(assignees.len(), 2);
    assert!(assignees.contains(&json!({"userId": member.id, "name": member.name})));
    assert!(assignees.contains(&json!({"userId": owner.id, "name": owner.name})));
    assert_eq!(props["members"], json!([]));

    app.patch(&task_path)
        .acting_as(&member)
        .json(json!({"assignee_id": outsider.id}))
        .await
        .assert_status(422);
    app.patch(&task_path)
        .acting_as(&member)
        .json(json!({"completed": true}))
        .await
        .assert_redirect_to(&path);
    app.assert_database_has("tasks", json!({"id": task_id, "assignee_id": member.id}))
        .await;
    app.assert_database_has(
        "tasks",
        json!({"title": "Shared task", "completed": false, "assignee_id": member.id}),
    )
    .await;
    app.patch(&task_path)
        .acting_as(&owner)
        .json(json!({"assignee_id": null}))
        .await
        .assert_redirect_to(&path);
    app.assert_database_has("tasks", json!({"id": task_id, "assignee_id": null}))
        .await;

    app.delete(format!("{path}/members/{}", member.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_no_content();
    app.assert_database_has(
        "tasks",
        json!({"title": "Shared task", "completed": false, "assignee_id": null}),
    )
    .await;
    app.get(&path).acting_as(&member).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn anonymous_task_writes_cannot_assign_accounts(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planner", &owner.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let response = app.get(&path).await;
    assert_eq!(response.assert_inertia().page().props["assignees"], json!([]));
    app.post(format!("{path}/tasks"))
        .json(json!({"title": "Not assigned", "assignee_id": owner.id}))
        .await
        .assert_status(422);
    Ok(())
}
