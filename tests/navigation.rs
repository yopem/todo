use app::models::{User, Workspace, new_id};
use laravel::testing::prelude::*;

#[laravel::test]
async fn workspace_links_accept_a_direct_visit(app: Application) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    let path = format!("/workspaces/{}", workspace.id);
    let project = format!("/projects/{}?layout=board", new_id());
    let label = format!("/labels/{}", new_id());
    for url in [
        "/inbox",
        "/today",
        "/upcoming?layout=calendar&date=2030-01-04&period=week",
        "/completed",
        "/drafts",
        "/trash",
        "/filters/priority",
        "/filters/no-date",
        &project,
        &label,
        "/filters/saved/a1b2c3",
    ] {
        let response = app.get(format!("{path}{url}")).acting_as(&user).await;
        response.assert_ok();
        assert_eq!(response.assert_inertia().page().component, "workspace");
    }
    app.get("/not-a-workspace-view").await.assert_status(404);
}

#[laravel::test]
async fn task_mutations_return_to_the_current_workspace_link(app: Application) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    let path = format!("/workspaces/{}", workspace.id);
    let url = format!("{path}/upcoming?layout=calendar&date=2030-01-04&period=week");
    let origin = app.config().app.url.trim_end_matches('/');
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .header("referer", format!("{origin}{url}"))
        .json(json!({"title": "Stay in calendar"}))
        .await
        .assert_redirect_to(&url);
    app.post(format!("{path}/tasks"))
        .acting_as(&user)
        .header("referer", "https://elsewhere.example/inbox")
        .json(json!({"title": "Stay on site"}))
        .await
        .assert_redirect_to(&path);
}
