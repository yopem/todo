use laravel::console::{Console, command};

use crate::models::Workspace;

/// Create a workspace for an existing user.
#[command("workspace:provision")]
async fn provision_workspace(owner_id: u64, name: String, console: &mut Console) -> laravel::Result<()> {
    let workspace = Workspace::create_with_owner(&name, owner_id).await?;
    console.line(workspace.id.to_string());

    Ok(())
}
