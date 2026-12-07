use app::models::{User, Workspace, WorkspaceMember, WorkspaceRole};
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn guests_must_sign_in_before_opening_the_workspace_list(app: Application) {
    app.get("/").await.assert_redirect_to("/auth/login");
}

#[laravel::test]
async fn self_hosted_home_opens_today_without_a_setup_form(app: Application) -> laravel::Result<()> {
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
