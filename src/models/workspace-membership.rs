use laravel::db;
use laravel::model::{create, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

#[model]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Workspace {
    pub(crate) async fn for_home(owner_id: Option<&str>) -> laravel::Result<Self> {
        db::transaction(async |tx| {
            tx.query("SELECT pg_advisory_xact_lock(hashtextextended('todo-home:' || $1, 0))")
                .bind(owner_id.unwrap_or("self-hosted"))
                .statement()
                .await?;

            let mut query = Self::query().order_by(Self::created_at.asc()).order_by(Self::id.asc());
            if let Some(owner_id) = owner_id {
                let owned = WorkspaceMember::query()
                    .filter(WorkspaceMember::user_id.eq(owner_id) & WorkspaceMember::role.eq(WorkspaceRole::Owner))
                    .get()
                    .await?;
                let ids: Vec<_> = owned.into_iter().map(|member| member.workspace_id).collect();
                query = query.filter(Self::name.eq("Personal") & Self::id.is_in(ids));
            }
            if let Some(workspace) = query.first().await? {
                return Ok(workspace);
            }
            if let Some(owner_id) = owner_id {
                return Self::create_with_owner("Personal", owner_id).await;
            }
            create!(Workspace {
                id: crate::models::new_id(),
                name: "Personal"
            })
            .await
        })
        .await
    }

    pub async fn create_with_owner(name: &str, owner_id: &str) -> laravel::Result<Self> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 255 {
            invalid!(name => "Enter a workspace name with 1 to 255 characters.");
        }

        db::transaction(async |_| {
            let workspace = create!(Workspace {
                id: crate::models::new_id(),
                name: name
            })
            .await?;
            create!(WorkspaceMember {
                id: crate::models::new_id(),
                workspace_id: &workspace.id,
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
    pub id: String,
    pub workspace_id: String,
    pub user_id: String,
    pub role: WorkspaceRole,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl WorkspaceMember {
    pub async fn find_for(workspace_id: &str, user_id: &str) -> laravel::Result<Option<Self>> {
        Self::first_where(Self::workspace_id.eq(workspace_id) & Self::user_id.eq(user_id)).await
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceRole {
    Owner,
    Member,
}
