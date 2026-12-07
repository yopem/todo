use app::models::{User, Workspace};
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test(app = app::testing::authenticated)]
async fn members_can_read_and_manage_their_own_plain_text_comments(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    add_member(&app, &workspace, &owner, &member).await;
    let task = create_task(&app, &workspace, &member, "Plan the trip").await;
    let path = format!("{task}/comments");
    assert_eq!(comments(&app, &path, &member).await, json!([]));

    let body = "<b>Not HTML</b>\nSecond line";
    app.post(&path)
        .acting_as(&member)
        .json(json!({"body": body, "user_id": owner.id, "task_id": "other", "created_at": "2000-01-01T00:00:00Z"}))
        .await
        .assert_redirect_to(&path);
    app.travel(1.minute());
    app.post(&path)
        .acting_as(&owner)
        .json(json!({"body": "Owner reply"}))
        .await
        .assert_redirect_to(&path);

    let list = comments(&app, &path, &owner).await;
    let first = &list[0];
    let id = first["id"].as_str().unwrap();
    let created = first["createdAt"].as_str().unwrap();
    assert!(created.parse::<laravel::time::Timestamp>().is_ok());
    assert_ne!(created, "2000-01-01T00:00:00Z");
    assert_eq!(
        first,
        &json!({"id": id, "body": body, "authorName": member.name, "createdAt": created, "canManage": false})
    );
    assert_eq!(list[1]["body"], "Owner reply");
    assert_eq!(comments(&app, &path, &member).await[0]["canManage"], true);
    let item = format!("{path}/{id}");

    app.patch(&item)
        .acting_as(&owner)
        .json(json!({"body": "No"}))
        .await
        .assert_forbidden();
    app.delete(&item).acting_as(&owner).await.assert_forbidden();
    for input in [
        json!({}),
        json!({"body": " \n "}),
        json!({"body": "x".repeat(5001)}),
        json!({"body": "nul\0byte"}),
    ] {
        app.post(&path)
            .acting_as(&member)
            .json(input.clone())
            .await
            .assert_invalid(&["body"]);
        app.patch(&item)
            .acting_as(&member)
            .json(input)
            .await
            .assert_invalid(&["body"]);
    }
    assert_eq!(comments(&app, &path, &member).await[0]["body"], body);
    app.patch(&item)
        .acting_as(&member)
        .json(json!({"body": "Edited"}))
        .await
        .assert_redirect_to(&path);
    let list = comments(&app, &path, &owner).await;
    assert_eq!(list[0]["body"], "Edited");
    assert_eq!(list[0]["createdAt"], created);
    app.delete(&item).acting_as(&member).await.assert_redirect_to(&path);
    let list = comments(&app, &path, &member).await;
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["body"], "Owner reply");
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn every_comment_route_requires_matching_task_and_workspace_access(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let other = Workspace::create_with_owner("Other", &member.id).await?;
    add_member(&app, &workspace, &owner, &member).await;
    let task = create_task(&app, &workspace, &owner, "Private task").await;
    let path = format!("{task}/comments");
    let sibling = format!(
        "{}/comments",
        create_task(&app, &workspace, &member, "Sibling task").await
    );
    let other_path = path.replacen(&workspace.id, &other.id, 1);
    let body = json!({"body": "Private comment"});
    app.post(&path)
        .acting_as(&member)
        .json(body.clone())
        .await
        .assert_redirect_to(&path);
    let list = comments(&app, &path, &member).await;
    let id = list[0]["id"].as_str().unwrap();
    let item = format!("{path}/{id}");
    let update = json!({"body": "Attempted change"});

    app.get(&path).await.assert_redirect_to("/auth/login");
    app.post(&path).json(update.clone()).await.assert_unauthorized();
    app.patch(&item).json(update.clone()).await.assert_unauthorized();
    app.delete(&item).json(json!({})).await.assert_unauthorized();

    assert_eq!(comments(&app, &sibling, &member).await, json!([]));
    let mismatched_item = format!("{sibling}/{id}");
    app.patch(&mismatched_item)
        .acting_as(&member)
        .json(update.clone())
        .await
        .assert_not_found();
    app.delete(&mismatched_item).acting_as(&member).await.assert_not_found();

    app.delete(format!("/workspaces/{}/members/{}", workspace.id, member.id))
        .acting_as(&owner)
        .await
        .assert_no_content();
    for (url, account) in [(&path, &outsider), (&path, &member), (&other_path, &member)] {
        let wrong_item = format!("{url}/{id}");
        app.get(url)
            .acting_as(account)
            .await
            .assert_not_found()
            .assert_dont_see("Private comment");
        app.post(url)
            .acting_as(account)
            .json(update.clone())
            .await
            .assert_not_found();
        app.patch(&wrong_item)
            .acting_as(account)
            .json(update.clone())
            .await
            .assert_not_found();
        app.delete(&wrong_item).acting_as(account).await.assert_not_found();
    }
    assert_eq!(comments(&app, &path, &owner).await[0]["body"], body["body"]);
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn task_trash_hides_comments_until_restore_and_permanent_deletion_removes_them(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let task = create_task(&app, &workspace, &owner, "Task").await;
    let path = format!("{task}/comments");
    let body = json!({"body": "Keep on restore"});
    app.post(&path)
        .acting_as(&owner)
        .json(body.clone())
        .await
        .assert_redirect_to(&path);
    let list = comments(&app, &path, &owner).await;
    let id = list[0]["id"].as_str().unwrap();
    let item = format!("{path}/{id}");
    app.delete(&task).acting_as(&owner).await.assert_redirect();
    app.get(&path).acting_as(&owner).await.assert_not_found();
    app.post(&path)
        .acting_as(&owner)
        .json(body.clone())
        .await
        .assert_not_found();
    app.patch(&item)
        .acting_as(&owner)
        .json(body.clone())
        .await
        .assert_not_found();
    app.delete(&item).acting_as(&owner).await.assert_not_found();
    app.delete(format!("{task}/trash"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    assert_eq!(comments(&app, &path, &owner).await[0]["id"], id);
    app.delete(&task).acting_as(&owner).await.assert_redirect();
    app.delete(format!("{task}/permanent"))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.assert_database_missing("task_comments", json!({"id": id})).await;
    Ok(())
}

#[laravel::test]
async fn anonymous_mode_does_not_allow_comment_reads_or_writes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &user.id).await?;
    let task = create_task(&app, &workspace, &user, "Task").await;
    let path = format!("{task}/comments");
    let item = format!("{path}/unavailable");
    app.get(&path).await.assert_not_found();
    app.post(&path)
        .json(json!({"body": "Anonymous"}))
        .await
        .assert_not_found();
    app.patch(&item)
        .json(json!({"body": "Anonymous"}))
        .await
        .assert_not_found();
    app.delete(&item).await.assert_not_found();
    app.get(&path).acting_as(&user).await.assert_not_found();
    Ok(())
}

async fn add_member(app: &Application, workspace: &Workspace, owner: &User, member: &User) {
    app.post(format!("/workspaces/{}/members", workspace.id))
        .acting_as(owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
}

async fn create_task(app: &Application, workspace: &Workspace, user: &User, title: &str) -> String {
    let base = format!("/workspaces/{}", workspace.id);
    app.post(format!("{base}/tasks"))
        .acting_as(user)
        .json(json!({"title": title}))
        .await
        .assert_redirect_to(&base);
    let response = app.get(&base).acting_as(user).await;
    let page = response.assert_inertia();
    let task = page.page().props["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|task| task["title"] == title)
        .unwrap();
    format!("{base}/tasks/{}", task["id"].as_str().unwrap())
}

async fn comments(app: &Application, path: &str, user: &User) -> Value {
    let response = app.get(path).acting_as(user).await;
    response.assert_ok().assert_header("cache-control", "private, no-store");
    let page = response.assert_inertia();
    assert_eq!(page.page().component, "task-comments");
    assert_eq!(page.page().props["commentsPath"], path);
    page.page().props["comments"].clone()
}
