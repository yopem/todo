use app::models::{User, Workspace};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn account_filters_survive_fresh_requests_and_support_edit_and_delete(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let base = format!("/workspaces/{}", workspace.id);
    let filters = format!("{base}/saved-filters");
    let query = r#""release plan" priority:p1 due:overdue"#;
    let created = app
        .post(&filters)
        .acting_as(&owner)
        .json(json!({"name": "Release", "query": query, "user_id": other.id, "workspace_id": "wrong"}))
        .await;

    let response = app.get(&base).acting_as(&owner).await;
    let inertia = response.assert_inertia();
    let id = inertia.page().props["savedFilters"][0]["id"].as_str().unwrap();
    let path_id = id.strip_prefix("filter:").unwrap();
    let view = format!("{base}/filters/saved/{path_id}");
    let resource = format!("{filters}/{path_id}");
    created.assert_redirect_to(&view);
    assert_eq!(
        inertia.page().props["savedFilters"],
        json!([{"id": id, "name": "Release", "query": query}])
    );

    app.patch(&resource)
        .acting_as(&owner)
        .json(json!({"name": "Today"}))
        .await
        .assert_status(422)
        .assert_invalid(&["query"]);
    app.patch(&resource)
        .acting_as(&owner)
        .header("x-inertia", "true")
        .json(json!({"name": "Today", "query": "due:today"}))
        .await
        .assert_status(303)
        .assert_redirect_to(&view);
    let response = app.get(&view).acting_as(&owner).await;
    assert_eq!(
        response.assert_inertia().page().props["savedFilters"],
        json!([{"id": id, "name": "Today", "query": "due:today"}])
    );

    app.delete(&resource)
        .acting_as(&owner)
        .header("x-inertia", "true")
        .await
        .assert_status(303)
        .assert_redirect_to(format!("{base}/today"));
    let response = app.get(&base).acting_as(&owner).await;
    assert_eq!(response.assert_inertia().page().props["savedFilters"], json!([]));
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn saved_filters_are_private_to_their_account_and_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let other = Workspace::create_with_owner("Other", &member.id).await?;
    let base = format!("/workspaces/{}", workspace.id);
    let other_base = format!("/workspaces/{}", other.id);
    let filters = format!("{base}/saved-filters");
    let body = json!({"name": "Personal", "query": "is:open"});

    app.post(format!("{base}/members"))
        .acting_as(&owner)
        .json(json!({"email": member.email}))
        .await
        .assert_no_content();
    app.post(&filters).json(body.clone()).await.assert_unauthorized();
    app.post(&filters)
        .acting_as(&outsider)
        .json(body.clone())
        .await
        .assert_not_found();
    app.post(&filters)
        .acting_as(&member)
        .json(body.clone())
        .await
        .assert_redirect();

    let response = app.get(&base).acting_as(&member).await;
    let inertia = response.assert_inertia();
    let id = inertia.page().props["savedFilters"][0]["id"].as_str().unwrap();
    let path_id = id.strip_prefix("filter:").unwrap();
    let view = format!("{base}/filters/saved/{path_id}");
    let resource = format!("{filters}/{path_id}");
    let wrong_resource = format!("{other_base}/saved-filters/{path_id}");

    let response = app.get(&view).acting_as(&owner).await;
    assert_eq!(response.assert_inertia().page().props["savedFilters"], json!([]));
    let response = app.get(&other_base).acting_as(&member).await;
    assert_eq!(response.assert_inertia().page().props["savedFilters"], json!([]));
    app.get(&view).acting_as(&outsider).await.assert_not_found();
    app.patch(&resource).json(body.clone()).await.assert_unauthorized();
    app.delete(&resource).json(json!({})).await.assert_unauthorized();
    for (path, user) in [(&resource, &owner), (&resource, &outsider), (&wrong_resource, &member)] {
        app.patch(path)
            .acting_as(user)
            .json(body.clone())
            .await
            .assert_not_found();
        app.delete(path).acting_as(user).await.assert_not_found();
    }
    let response = app.get(&view).acting_as(&member).await;
    assert_eq!(
        response.assert_inertia().page().props["savedFilters"],
        json!([{"id": id, "name": "Personal", "query": "is:open"}])
    );

    app.delete(format!("{base}/members/{}", member.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_no_content();
    app.get(&view).acting_as(&member).await.assert_not_found();
    app.post(&filters)
        .acting_as(&member)
        .json(body.clone())
        .await
        .assert_not_found();
    app.patch(&resource)
        .acting_as(&member)
        .json(body)
        .await
        .assert_not_found();
    app.delete(&resource).acting_as(&member).await.assert_not_found();
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn account_filters_reject_blank_and_oversized_fields(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let base = format!("/workspaces/{}", workspace.id);
    let filters = format!("{base}/saved-filters");
    for body in [
        json!({"name": " ", "query": ""}),
        json!({"name": "n".repeat(101), "query": "x".repeat(501)}),
    ] {
        app.post(&filters)
            .acting_as(&owner)
            .json(body)
            .await
            .assert_status(422)
            .assert_invalid(&["name", "query"]);
    }
    let response = app.get(&base).acting_as(&owner).await;
    assert_eq!(response.assert_inertia().page().props["savedFilters"], json!([]));
    Ok(())
}

#[laravel::test]
async fn anonymous_mode_does_not_store_account_filters(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workspace = create!(Workspace {
        id: app::models::new_id(),
        name: "Planning"
    })
    .await?;
    let base = format!("/workspaces/{}", workspace.id);
    let response = app
        .get(format!("{base}/filters/saved/12345678-1234-1234-1234-123456789abc"))
        .await;
    assert_eq!(response.assert_inertia().page().props["savedFilters"], json!([]));
    app.post(format!("{base}/saved-filters"))
        .acting_as(&user)
        .json(json!({"name": "Not synced", "query": "due:today"}))
        .await
        .assert_unauthorized();
    app.assert_database_count("saved_filters", 0).await;
    Ok(())
}
