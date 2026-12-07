use app::models::{User, Workspace, WorkspaceMember, WorkspaceRole};
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn only_the_owner_can_add_or_remove_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Planning", &owner.id).await?;
    let members = format!("/workspaces/{}/members", workspace.id);
    let body = json!({"email": member.email});

    app.post(&members).json(body.clone()).await.assert_unauthorized();
    app.post(&members)
        .acting_as(&outsider)
        .json(body.clone())
        .await
        .assert_not_found();
    app.post(&members)
        .acting_as(&owner)
        .json(body.clone())
        .await
        .assert_no_content();
    app.post(&members)
        .acting_as(&owner)
        .json(body)
        .await
        .assert_no_content();
    assert_eq!(
        WorkspaceMember::find_for(&workspace.id, &member.id)
            .await?
            .unwrap()
            .role,
        WorkspaceRole::Member,
    );
    app.post(&members)
        .acting_as(&member)
        .json(json!({"email": outsider.email}))
        .await
        .assert_forbidden();
    app.delete(format!("{members}/{}", owner.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_forbidden();
    app.delete(format!("{members}/{}", member.id))
        .acting_as(&owner)
        .json(json!({}))
        .await
        .assert_no_content();
    assert!(WorkspaceMember::find_for(&workspace.id, &member.id).await?.is_none());

    Ok(())
}
