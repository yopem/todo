use app::models::{User, Workspace};
use laravel::testing::prelude::*;
use serde_json::Value;

async fn props(app: &Application, path: &str, user: &User) -> Value {
    let response = app.get(path).acting_as(user).await;
    response.assert_ok();
    json!(response.assert_inertia().page().props)
}

fn id(data: &Value, kind: &str, field: &str, value: &str) -> String {
    data[kind]
        .as_array()
        .unwrap()
        .iter()
        .find(|item| item[field] == value)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[laravel::test(app = app::testing::authenticated)]
async fn restriction_applies_to_all_project_data_and_routes(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let granted = User::factory().create().await?;
    let denied = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let base = format!("/workspaces/{}", workspace.id);
    for member in [&granted, &denied] {
        app.post(format!("{base}/members"))
            .acting_as(&owner)
            .json(json!({"email": member.email}))
            .await
            .assert_no_content();
    }
    for name in ["Restricted marker", "Shared marker"] {
        app.post(format!("{base}/projects"))
            .acting_as(&owner)
            .json(json!({"name": name}))
            .await
            .assert_redirect_to(&base);
    }
    let data = props(&app, &base, &denied).await;
    let project = id(&data, "projects", "name", "Restricted marker");
    let shared_project = id(&data, "projects", "name", "Shared marker");
    let project_url = format!("{base}/projects/{project}");
    let access = format!("{project_url}/access");
    let feed = format!("{base}/calendar.ics");
    app.get(&project_url).acting_as(&denied).await.assert_ok();
    app.get(&project_url).await.assert_redirect_to("/auth/login");
    app.get(&feed).await.assert_status(401);
    for (name, project_id) in [("Restricted section", &project), ("Shared section", &shared_project)] {
        app.post(format!("{base}/sections"))
            .acting_as(&denied)
            .json(json!({"name": name, "project_id": project_id}))
            .await
            .assert_redirect_to(&base);
    }
    let data = props(&app, &base, &owner).await;
    let section = id(&data, "sections", "name", "Restricted section");
    let shared_section = id(&data, "sections", "name", "Shared section");
    for input in [
        json!({"title": "Restricted dated", "project_id": project, "section_id": section, "due_date": "2030-01-01", "description": "Hidden calendar description"}),
        json!({"title": "Restricted draft", "project_id": project, "status": "draft"}),
        json!({"title": "Restricted trash", "project_id": project}),
        json!({"title": "Restricted completed", "project_id": project, "completed": true}),
        json!({"title": "Shared dated", "project_id": shared_project, "due_date": "2030-01-01"}),
        json!({"title": "Inbox dated", "due_date": "2030-01-01"}),
    ] {
        app.post(format!("{base}/tasks"))
            .acting_as(&denied)
            .json(input)
            .await
            .assert_redirect_to(&base);
    }
    let data = props(&app, &base, &owner).await;
    let task = id(&data, "tasks", "title", "Restricted dated");
    let trashed = id(&data, "tasks", "title", "Restricted trash");
    let shared_task = id(&data, "tasks", "title", "Shared dated");
    app.delete(format!("{base}/tasks/{trashed}"))
        .acting_as(&owner)
        .await
        .assert_redirect_to(&base);
    app.get(&feed).acting_as(&denied).await.assert_see("Restricted dated");
    let restriction = json!({"restricted": true, "member_ids": [granted.id]});
    app.patch(&access).json(restriction.clone()).await.assert_status(401);
    app.patch(&access)
        .acting_as(&denied)
        .json(restriction.clone())
        .await
        .assert_forbidden();
    app.patch(&access)
        .acting_as(&owner)
        .json(json!({"restricted": true, "member_ids": [granted.id, outsider.id]}))
        .await
        .assert_status(422);
    app.get(&project_url).acting_as(&denied).await.assert_ok();
    let workspace_id = &workspace.id;
    laravel::db::query!(
        "INSERT INTO calendar_sync_connections (workspace_id, collection_url, username, running)
         VALUES ({workspace_id}, 'https://example.test/calendar/', 'test', true)"
    )
    .insert()
    .await?;
    app.patch(&access)
        .acting_as(&owner)
        .json(restriction.clone())
        .await
        .assert_status(422);
    app.get(&project_url).acting_as(&denied).await.assert_ok();
    laravel::db::query!("UPDATE calendar_sync_connections SET running = false WHERE workspace_id = {workspace_id}")
        .update()
        .await?;
    app.patch(&access)
        .acting_as(&owner)
        .json(restriction.clone())
        .await
        .assert_redirect_to(&base);
    app.get(&project_url).acting_as(&denied).await.assert_not_found();
    let granted_props = props(&app, &project_url, &granted).await;
    assert_eq!(granted_props["projectAccess"], json!({}));
    let owner_props = props(&app, &project_url, &owner).await;
    assert_eq!(owner_props["projectAccess"][&project], json!([granted.id]));
    assert!(owner_props["projectAccess"].get(&shared_project).is_none());
    for view in ["", "/today", "/drafts", "/trash", "/completed", "/filters/priority"] {
        let visible = props(&app, &format!("{base}{view}"), &denied).await.to_string();
        for secret in [
            &project,
            &section,
            &task,
            &trashed,
            "Restricted",
            "Hidden calendar description",
        ] {
            assert!(!visible.contains(secret), "{view}: {secret}");
        }
        assert!(visible.contains("Shared dated") && visible.contains("Inbox dated"));
    }
    for (user, can_see) in [(&owner, true), (&granted, true), (&denied, false)] {
        let calendar = app.get(&feed).acting_as(user).await;
        calendar.assert_see("Shared dated");
        calendar.assert_see("Inbox dated");
        if can_see {
            calendar.assert_see("Restricted dated");
        } else {
            calendar.assert_dont_see("Restricted dated");
            calendar.assert_dont_see("Hidden calendar description");
        }
    }
    for (kind, item) in [("projects", &project), ("sections", &section), ("tasks", &task)] {
        let endpoint = format!("{base}/{kind}/{item}");
        app.patch(&endpoint)
            .acting_as(&denied)
            .json(json!({}))
            .await
            .assert_not_found();
        app.delete(&endpoint).acting_as(&denied).await.assert_not_found();
        app.delete(&endpoint).acting_as(&owner).await.assert_redirect_to(&base);
        for action in ["trash", "permanent"] {
            app.delete(format!("{endpoint}/{action}"))
                .acting_as(&denied)
                .await
                .assert_not_found();
        }
        app.delete(format!("{endpoint}/trash"))
            .acting_as(&granted)
            .await
            .assert_redirect_to(&base);
    }
    for (kind, payload) in [
        ("sections", json!({"name": "Denied section", "project_id": project})),
        ("tasks", json!({"title": "Denied task", "project_id": project})),
        (
            "tasks",
            json!({"title": "Denied section target", "section_id": section}),
        ),
        ("tasks", json!({"title": "Denied child", "parent_id": task})),
    ] {
        app.post(format!("{base}/{kind}"))
            .acting_as(&denied)
            .json(payload)
            .await
            .assert_status(422);
    }
    for (kind, item) in [("sections", shared_section), ("tasks", shared_task)] {
        app.patch(format!("{base}/{kind}/{item}"))
            .acting_as(&denied)
            .json(json!({"project_id": project}))
            .await
            .assert_status(422);
    }
    app.post(format!("{base}/tasks"))
        .acting_as(&granted)
        .json(json!({"title": "Restricted child", "project_id": project, "section_id": section, "parent_id": task}))
        .await
        .assert_redirect_to(&base);
    let data = props(&app, &base, &owner).await;
    let child = id(&data, "tasks", "title", "Restricted child");
    app.patch(format!("{base}/tasks/{child}"))
        .acting_as(&granted)
        .json(json!({"title": "Restricted child edited"}))
        .await
        .assert_redirect_to(&base);
    app.delete(format!("{base}/tasks/{trashed}/permanent"))
        .acting_as(&granted)
        .await
        .assert_redirect_to(&base);

    app.patch(&access)
        .acting_as(&owner)
        .json(json!({"restricted": true, "member_ids": []}))
        .await
        .assert_redirect_to(&base);
    app.get(&project_url).acting_as(&granted).await.assert_not_found();
    assert_eq!(
        props(&app, &project_url, &owner).await["projectAccess"][&project],
        json!([])
    );
    app.patch(&access)
        .acting_as(&owner)
        .json(restriction)
        .await
        .assert_redirect_to(&base);
    app.delete(format!("{base}/members/{}", granted.id))
        .acting_as(&owner)
        .await
        .assert_no_content();
    app.get(&project_url).acting_as(&granted).await.assert_not_found();
    app.post(format!("{base}/members"))
        .acting_as(&owner)
        .json(json!({"email": granted.email}))
        .await
        .assert_no_content();
    app.get(&project_url).acting_as(&granted).await.assert_not_found();
    app.patch(&access)
        .acting_as(&owner)
        .json(json!({"restricted": false, "member_ids": []}))
        .await
        .assert_redirect_to(&base);
    app.get(&project_url).acting_as(&granted).await.assert_ok();
    app.get(&project_url).acting_as(&denied).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn trusted_anonymous_planner_and_feed_do_not_apply_member_restrictions(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Trusted planner", &owner.id).await?;
    let base = format!("/workspaces/{}", workspace.id);
    app.post(format!("{base}/projects"))
        .json(json!({"name": "Trusted marker"}))
        .await
        .assert_redirect_to(&base);
    let page = app.get(&base).await;
    let project = id(
        &json!(page.assert_inertia().page().props),
        "projects",
        "name",
        "Trusted marker",
    );
    let project_url = format!("{base}/projects/{project}");
    app.post(format!("{base}/tasks"))
        .json(json!({"title": "Trusted task", "project_id": project, "due_date": "2030-01-01"}))
        .await
        .assert_redirect_to(&base);
    laravel::db::query!("UPDATE projects SET restricted = true WHERE id = {project}")
        .update()
        .await?;
    app.get(&project_url).await.assert_ok();
    app.get(format!("{base}/calendar.ics")).await.assert_see("Trusted task");
    app.patch(format!("{project_url}/access"))
        .json(json!({"restricted": false, "member_ids": []}))
        .await
        .assert_forbidden();
    Ok(())
}
