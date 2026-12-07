use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;
use laravel::validation::invalid;

use crate::models::{Workspace, WorkspaceMember, WorkspaceRole};

/// Create a workspace for an existing user.
#[command("workspace:provision")]
async fn provision_workspace(owner_id: String, name: String, console: &mut Console) -> laravel::Result<()> {
    let workspace = Workspace::create_with_owner(&name, &owner_id).await?;
    console.line(&workspace.id);

    Ok(())
}

/// Assign an owner to the unclaimed workspace made during migration.
#[command("workspace:claim-legacy")]
async fn claim_legacy(workspace_id: String, owner_id: String, console: &mut Console) -> laravel::Result<()> {
    db::transaction(async |_| {
        Workspace::query()
            .filter(Workspace::id.eq(&workspace_id) & Workspace::name.eq("Legacy workspace"))
            .lock_for_update()
            .first_or_fail()
            .await?;
        if WorkspaceMember::first_where(WorkspaceMember::workspace_id.eq(&workspace_id))
            .await?
            .is_some()
        {
            invalid!(workspace_id => "This workspace already has members.");
        }
        create!(WorkspaceMember {
            id: crate::models::new_id(),
            workspace_id: &workspace_id,
            user_id: owner_id,
            role: WorkspaceRole::Owner,
        })
        .await?;
        Ok(())
    })
    .await?;
    console.line(&workspace_id);
    Ok(())
}
