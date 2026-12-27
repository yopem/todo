use app::models::{User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn task_data_is_private_to_workspace_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Private planning", &owner.id).await?;
    let other = Workspace::create_with_owner("Other planning", &outsider.id).await?;
    let path = format!("/workspaces/{}", workspace.id);
    let other_path = format!("/workspaces/{}", other.id);
    let tasks = format!("{path}/tasks");

    app.get(&path).await.assert_redirect_to("/auth/login");
    app.get(&path).acting_as(&outsider).await.assert_not_found();
    app.get(format!("{path}/calendar.ics"))
        .acting_as(&outsider)
        .await
        .assert_not_found();
    app.post(format!("{path}/members"))
        .acting_as(&owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
    app.post(&tasks)
        .acting_as(&member)
        .json(json!({"title": "Private appointment", "due_date": "2030-03-01"}))
        .await
        .assert_redirect_to(&path);

    let response = app.get(&path).acting_as(&owner).await;
    let inertia = response.assert_inertia();
    let id = inertia.page().props["tasks"][0]["id"].as_str().unwrap();
    let targeted = format!("{tasks}/{id}");
    assert_eq!(inertia.page().props["tasks"][0]["title"], "Private appointment");
    app.patch(format!("{other_path}/tasks/{id}"))
        .acting_as(&outsider)
        .json(json!({"title": "Not authorized"}))
        .await
        .assert_not_found();
    app.post(format!("{other_path}/tasks"))
        .acting_as(&outsider)
        .json(json!({"title": "Cross-workspace subtask", "parent_id": id}))
        .await
        .assert_status(422);
    app.patch(&targeted)
        .acting_as(&owner)
        .json(json!({"title": "Shared edit"}))
        .await
        .assert_redirect_to(&path);
    app.get(format!("{path}/calendar.ics"))
        .acting_as(&member)
        .await
        .assert_see("Shared edit");
    app.get(format!("{other_path}/calendar.ics"))
        .acting_as(&outsider)
        .await
        .assert_dont_see("Shared edit");
    app.delete(format!("{path}/members/{}", member.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_no_content();
    app.patch(targeted)
        .acting_as(&member)
        .json(json!({"title": "Removed member edit"}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn workspace_creation_uses_nids_and_only_workspace_routes(app: Application) -> laravel::Result<()> {
    let account = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let empty = app.get("/workspaces").acting_as(&account).await;
    assert_eq!(empty.assert_inertia().page().props["workspaces"], json!([]));
    let response = app
        .post("/workspaces")
        .acting_as(&account)
        .json(json!({"name": "New workspace"}))
        .await;
    response.assert_redirect();
    let list = app.get("/workspaces").acting_as(&account).await;
    let page = list.assert_inertia();
    assert_eq!(page.page().component, "workspaces");
    assert_eq!(page.page().props["userName"], account.name);
    assert_eq!(page.page().props["userEmail"], account.email);
    let workspaces = page.page().props["workspaces"].as_array().unwrap();
    assert_eq!(workspaces.len(), 1);
    assert_eq!(workspaces[0]["name"], "New workspace");
    assert_eq!(workspaces[0]["role"], "owner");
    let id = workspaces[0]["id"].as_str().unwrap();
    for nid in [account.id.as_str(), id] {
        assert_eq!(nid.len(), 21);
        assert!(nid.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    }
    let path = format!("/workspaces/{id}");
    response.assert_redirect_to(&path);
    let show = app.get(&path).acting_as(&account).await;
    let page = show.assert_inertia();
    assert_eq!(page.page().props["workspaceId"], id);
    assert_eq!(page.page().props["accountId"], account.id);
    assert_eq!(page.page().props["accountName"], account.name);
    assert_eq!(page.page().props["accountEmail"], account.email);
    assert_eq!(page.page().props["members"][0]["userId"], account.id);
    let other = app.get("/workspaces").acting_as(&outsider).await;
    assert_eq!(other.assert_inertia().page().props["workspaces"], json!([]));
    app.get("/today").acting_as(&account).await.assert_not_found();
    app.get("/calendar.ics").await.assert_not_found();
    app.post("/tasks")
        .json(json!({"title": "Unscoped write"}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn resources_and_relationships_cannot_cross_workspace_boundaries(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let first = Workspace::create_with_owner("First", &owner.id).await?;
    let second = Workspace::create_with_owner("Second", &owner.id).await?;
    let first = format!("/workspaces/{}", first.id);
    let second = format!("/workspaces/{}", second.id);
    for resource in ["projects", "labels"] {
        app.post(format!("{first}/{resource}"))
            .acting_as(&owner)
            .json(json!({"name": "Scoped"}))
            .await
            .assert_redirect_to(&first);
    }
    let result = app.get(&first).acting_as(&owner).await;
    let page = result.assert_inertia();
    let project = page.page().props["projects"][0]["id"].as_str().unwrap();
    let label = page.page().props["labels"][0]["id"].as_str().unwrap();
    app.post(format!("{first}/sections"))
        .acting_as(&owner)
        .json(json!({"name": "Scoped", "project_id": project}))
        .await
        .assert_redirect_to(&first);
    let result = app.get(&first).acting_as(&owner).await;
    let page = result.assert_inertia();
    let section = page.page().props["sections"][0]["id"].as_str().unwrap();
    for (resource, id) in [("projects", project), ("labels", label), ("sections", section)] {
        app.patch(format!("{second}/{resource}/{id}"))
            .acting_as(&owner)
            .json(json!({"name": "Wrong workspace"}))
            .await
            .assert_not_found();
        app.delete(format!("{second}/{resource}/{id}"))
            .acting_as(&owner)
            .await
            .assert_not_found();
    }
    app.post(format!("{second}/sections"))
        .acting_as(&owner)
        .json(json!({"name": "Invalid", "project_id": project}))
        .await
        .assert_status(422);
    for body in [
        json!({"title": "Wrong project", "project_id": project}),
        json!({"title": "Wrong section", "section_id": section}),
        json!({"title": "Wrong label", "labels": [label]}),
    ] {
        app.post(format!("{second}/tasks"))
            .acting_as(&owner)
            .json(body)
            .await
            .assert_status(422);
    }
    let result = app.get(&second).acting_as(&owner).await;
    let page = result.assert_inertia();
    for resource in ["projects", "labels", "sections", "tasks"] {
        assert_eq!(page.page().props[resource], json!([]));
    }
    Ok(())
}
