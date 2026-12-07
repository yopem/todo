use laravel::auth::Auth;
use laravel::db::{self, sqlx::AssertSqlSafe};
use laravel::http::HeaderMap;
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use serde::Deserialize;

use super::{
    task_activity,
    workspace::{lock_workspace, return_to_workspace},
};
use crate::models::{ResourceStatus, User};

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
        workspace_id, id, auth, matches!(resource, Resource::Tasks).then_some("trashed"),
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
        &workspace_id, &id, &auth, matches!(resource, Resource::Tasks).then_some("restored"),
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
        &workspace_id,
        &id,
        &auth,
        None,
    )
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

async fn change(
    sql: &str,
    workspace_id: &str,
    id: &str,
    auth: &Auth<User>,
    action: Option<&str>,
) -> laravel::Result<()> {
    db::transaction(async |tx| {
        lock_workspace(workspace_id, auth).await?;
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
        if let Some(action) = action {
            task_activity::record(workspace_id, id, auth, action).await?;
        }
        Ok(())
    })
    .await
}
