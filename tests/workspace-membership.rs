use app::models::{User, Workspace, WorkspaceMember, WorkspaceRole, new_id};
use laravel::db::{self, values};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn membership_lookup_requires_both_ids(_app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let first = Workspace::create_with_owner("First workspace", &owner.id).await?;
    let second = Workspace::create_with_owner("Second workspace", &member.id).await?;
    create!(WorkspaceMember {
        id: new_id(),
        workspace_id: &first.id,
        user_id: &member.id,
        role: WorkspaceRole::Member,
    })
    .await?;

    assert_eq!(first.name, "First workspace");
    let owner_membership = WorkspaceMember::find_for(&first.id, &owner.id).await?.unwrap();
    assert_eq!(owner_membership.role, WorkspaceRole::Owner);
    let member_membership = WorkspaceMember::find_for(&first.id, &member.id).await?.unwrap();
    assert_eq!(member_membership.role, WorkspaceRole::Member);
    assert!(WorkspaceMember::find_for(&second.id, &owner.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn workspace_creation_rolls_back_when_owner_is_missing(app: Application) -> laravel::Result<()> {
    let error = Workspace::create_with_owner("No owner", "missing").await.unwrap_err();
    assert!(db::is_foreign_key_violation(&error), "{error}");
    app.assert_database_missing("workspaces", json!({ "name": "No owner" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn membership_rejects_duplicates_unknown_roles_and_unknown_workspaces(_app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Membership constraints", &owner.id).await?;

    type Violation = fn(&laravel::Error) -> bool;
    let cases: [(_, _, _, Violation); 3] = [
        (&workspace.id, &owner.id, "member", db::is_unique_violation),
        (&workspace.id, &member.id, "admin", db::is_check_violation),
        (&new_id(), &member.id, "member", db::is_foreign_key_violation),
    ];
    for (workspace_id, user_id, role, violates_constraint) in cases {
        let result = db::transaction(async |_| {
            let now = laravel::now().timestamp();
            db::table("workspace_members")
                .insert(values! { id: new_id(), workspace_id: &workspace_id, user_id: user_id, role: role, created_at: now, updated_at: now })
                .await?;
            Ok(())
        })
        .await;
        let error = result.unwrap_err();
        assert!(violates_constraint(&error), "{error}");
    }

    Ok(())
}

#[laravel::test]
async fn deleting_either_parent_removes_its_membership(_app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let member = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Membership cleanup", &owner.id).await?;
    let member_id = member.id.clone();
    let workspace_id = workspace.id.clone();
    create!(WorkspaceMember {
        id: new_id(),
        workspace_id: &workspace_id,
        user_id: &member_id,
        role: WorkspaceRole::Member,
    })
    .await?;

    member.delete().await?;
    assert!(WorkspaceMember::find_for(&workspace_id, &member_id).await?.is_none());
    assert!(WorkspaceMember::find_for(&workspace_id, &owner.id).await?.is_some());

    workspace.delete().await?;
    assert!(WorkspaceMember::find_for(&workspace_id, &owner.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn operator_can_assign_the_legacy_workspace_once(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other = User::factory().create().await?;
    let legacy = create!(Workspace {
        id: new_id(),
        name: "Legacy workspace"
    })
    .await?;
    let workspace_id = &legacy.id;

    app.command_args(["workspace:claim-legacy", workspace_id, "0"])
        .await
        .assert_failed();
    app.command_args(["workspace:claim-legacy", workspace_id, &owner.id])
        .await
        .assert_successful();
    app.command_args(["workspace:claim-legacy", workspace_id, &other.id])
        .await
        .assert_failed();
    let membership = WorkspaceMember::find_for(&legacy.id, &owner.id).await?.unwrap();
    assert_eq!(membership.role, WorkspaceRole::Owner);
    assert!(WorkspaceMember::find_for(&legacy.id, &other.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn operator_can_provision_a_workspace_for_an_existing_user(app: Application) -> laravel::Result<()> {
    let original_count = Workspace::query().get().await?.len();
    let owner = User::factory().create().await?;
    app.command_args(["workspace:provision", &owner.id, "Provisioned workspace"])
        .await
        .assert_successful();
    let workspace = Workspace::query()
        .filter(Workspace::name.eq("Provisioned workspace"))
        .first_or_fail()
        .await?;
    let membership = WorkspaceMember::find_for(&workspace.id, &owner.id).await?.unwrap();
    assert_eq!(membership.role, WorkspaceRole::Owner);

    app.command_args(["workspace:provision", "0", "Rejected workspace"])
        .await
        .assert_failed();
    app.assert_database_missing("workspaces", json!({ "name": "Rejected workspace" }))
        .await;

    app.command_args(["workspace:provision", &owner.id, "   "])
        .await
        .assert_failed();
    assert_eq!(Workspace::query().get().await?.len(), original_count + 1);

    Ok(())
}
