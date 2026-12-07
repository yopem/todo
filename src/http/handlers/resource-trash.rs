use laravel::auth::Auth;
use laravel::db::{self, sqlx::AssertSqlSafe};
use laravel::http::HeaderMap;
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use serde::Deserialize;

use super::workspace::{lock_workspace, return_to_workspace};
use crate::models::{Project, ResourceStatus, User};

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Resource {
    Projects,
    Sections,
    Labels,
    Tasks,
}

impl Resource {
    fn table(&self) -> &'static str {
        match self {
            Self::Projects => "projects",
            Self::Sections => "sections",
            Self::Labels => "labels",
            Self::Tasks => "tasks",
        }
    }

    fn project_column(&self) -> Option<&'static str> {
        match self {
            Self::Projects => Some("id"),
            Self::Sections | Self::Tasks => Some("project_id"),
            Self::Labels => None,
        }
    }
}

pub(super) fn validate_status(status: &Sometimes<ResourceStatus>) -> laravel::Result<()> {
    if status.present() == Some(&ResourceStatus::InTrash) {
        invalid!(status => "Use the trash action to put this item in the trash.");
    }
    Ok(())
}

pub(super) async fn put(resource: Resource, workspace_id: &str, id: &str, auth: &Auth<User>) -> laravel::Result<()> {
    let table = resource.table();
    change(
        &format!("UPDATE {table} SET trashed_from_draft = status = 'draft', status = 'in_trash' WHERE workspace_id = $1 AND id = $2 AND status <> 'in_trash'"),
        &resource, workspace_id, id, auth,
    )
    .await
}

pub async fn destroy(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, resource, id)): Params<(String, Resource, String)>,
) -> laravel::Result<Redirect> {
    let table = resource.table();
    change(
        &format!("UPDATE {table} SET status = CASE WHEN trashed_from_draft THEN 'draft' ELSE 'active' END, trashed_from_draft = false WHERE workspace_id = $1 AND id = $2 AND status = 'in_trash'"),
        &resource, &workspace_id, &id, &auth,
    )
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn purge(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, resource, id)): Params<(String, Resource, String)>,
) -> laravel::Result<Redirect> {
    let table = resource.table();
    change(
        &format!("DELETE FROM {table} WHERE workspace_id = $1 AND id = $2 AND status = 'in_trash'"),
        &resource,
        &workspace_id,
        &id,
        &auth,
    )
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

async fn change(
    sql: &str,
    resource: &Resource,
    workspace_id: &str,
    id: &str,
    auth: &Auth<User>,
) -> laravel::Result<()> {
    db::transaction(async |tx| {
        let member = lock_workspace(workspace_id, auth).await?;
        if let Some(scope) = resource
            .project_column()
            .and_then(|column| Project::visible_by(column, member.as_ref()))
            && !db::table(resource.table())
                .filter(db::col("workspace_id").eq(workspace_id) & db::col("id").eq(id) & scope)
                .exists()
                .await?
        {
            return Err(laravel::abort(404));
        }
        if tx
            .query(AssertSqlSafe(sql))
            .bind(workspace_id)
            .bind(id)
            .statement()
            .await?
            .rows_affected()
            == 0
        {
            return Err(laravel::abort(404));
        }
        Ok(())
    })
    .await
}
