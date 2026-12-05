use laravel::db;
use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

#[model]
pub struct Workspace {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Workspace {
    pub async fn create_with_owner(name: &str, owner_id: u64) -> laravel::Result<Self> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 255 {
            invalid!(name => "Enter a workspace name with 1 to 255 characters.");
        }

        db::transaction(async |_| {
            let workspace = create!(Workspace { name: name }).await?;
            create!(WorkspaceMember {
                workspace_id: workspace.id,
                user_id: owner_id,
                role: WorkspaceRole::Owner,
            })
            .await?;
            Ok(workspace)
        })
        .await
    }
}

#[model]
pub struct WorkspaceMember {
    pub id: i64,
    pub workspace_id: i64,
    pub user_id: u64,
    pub role: WorkspaceRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WorkspaceMember {
    pub async fn find_for(workspace_id: i64, user_id: u64) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::workspace_id.eq(workspace_id) & Self::user_id.eq(user_id)).await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    Owner,
    Member,
}
