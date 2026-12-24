use app::models::{User, Workspace, WorkspaceMember, WorkspaceRole};
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn guests_can_preview_todo_without_opening_a_workspace(app: Application) -> laravel::Result<()> {
    let home = app.get("/").await;
    home.assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_see("Make room for today.")
        .assert_see(r#"rel="canonical""#)
        .assert_dont_see("noindex");
    let landing = home.assert_inertia();
    assert_eq!(landing.page().component, "welcome");
    assert_eq!(landing.page().props["actionUrl"], "/auth/login");
    app.get("/home").await.assert_redirect_to("/");
    assert!(landing.page().props.get("workspaces").is_none());
    assert_eq!(Workspace::query().count().await?, 0);
    app.get("/workspaces").await.assert_redirect_to("/auth/login");
    Ok(())
}

#[laravel::test]
async fn self_hosted_home_opens_today_without_a_setup_form(app: Application) -> laravel::Result<()> {
    app.get("/home").await.assert_redirect_to("/");
    let first = app.get("/").await;
    let personal = Workspace::first_where(Workspace::name.eq("Personal")).await?.unwrap();
    let today = format!("/workspaces/{}/today", personal.id);
    first.assert_redirect_to(&today);
    app.get(&today).await.assert_ok();
    app.post("/workspaces")
        .form([("name", "Other workspace")])
        .await
        .assert_redirect();
    app.get("/").await.assert_redirect_to(&today);
    assert_eq!(
        Workspace::query()
            .filter(Workspace::name.eq("Personal"))
            .count()
            .await?,
        1
    );
    Ok(())
}

#[laravel::test(app = app::testing::authenticated)]
async fn signed_in_home_creates_and_reuses_the_accounts_personal_workspace(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let preview = app.get("/home").acting_as(&user).await;
    preview.assert_ok().assert_header("cache-control", "no-store");
    let landing = preview.assert_inertia();
    assert_eq!(landing.page().component, "welcome");
    assert_eq!(landing.page().props["actionUrl"], "/");
    assert!(landing.page().props.get("workspaces").is_none());
    assert_eq!(Workspace::query().count().await?, 0);
    let other = User::factory().create().await?;
    Workspace::create_with_owner("Personal", &other.id).await?;
    let first = app.get("/").acting_as(&user).await;
    let memberships = WorkspaceMember::query()
        .filter(WorkspaceMember::user_id.eq(&user.id))
        .get()
        .await?;
    assert_eq!(memberships.len(), 1);
    let membership = &memberships[0];
    assert_eq!(membership.role, WorkspaceRole::Owner);
    assert_eq!(
        Workspace::find_or_fail(&membership.workspace_id).await?.name,
        "Personal"
    );
    let today = format!("/workspaces/{}/today", membership.workspace_id);
    first.assert_redirect_to(&today);
    app.get(&today).acting_as(&user).await.assert_ok();
    app.get("/").acting_as(&user).await.assert_redirect_to(&today);
    assert_eq!(
        WorkspaceMember::query()
            .filter(WorkspaceMember::user_id.eq(&user.id))
            .count()
            .await?,
        1
    );
    Ok(())
}
