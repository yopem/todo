use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use super::workspace::{WorkspaceParams, workspace_page};
use crate::config::services::auth_enabled;
use crate::models::{User, Workspace};

const PAGE_SIZE: usize = 50;

#[laravel::query]
pub struct ActivityQuery {
    #[validate(min_value(1))]
    before: Option<i64>,
}

#[derive(db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct ActivityRow {
    id: i64,
    task_title: String,
    actor_name: Option<String>,
    captured_at: Timestamp,
    action: String,
}

pub async fn index(
    Params(WorkspaceParams { workspace_id }): Params<WorkspaceParams>,
    Query(query): Query<ActivityQuery>,
) -> laravel::Result<Page> {
    let workspace = Workspace::find_or_fail(&workspace_id).await?;
    let before = query.before.unwrap_or(i64::MAX);
    let signed_in = auth_enabled();
    let limit = PAGE_SIZE as i64 + 1;
    let mut events = db::query!(
        "SELECT activity.id, tasks.title AS task_title, users.name AS actor_name,
                activity.captured_at, activity.action
         FROM task_activity AS activity
         JOIN tasks ON tasks.workspace_id = activity.workspace_id AND tasks.id = activity.task_id
         LEFT JOIN workspace_members AS member ON member.workspace_id = activity.workspace_id
             AND member.user_id = activity.actor_id AND {signed_in}
         LEFT JOIN users ON users.id = member.user_id
         WHERE activity.workspace_id = {workspace_id} AND activity.id < {before}
         ORDER BY activity.id DESC LIMIT {limit}"
    )
    .select_as::<ActivityRow>()
    .await?;
    let has_more = events.len() > PAGE_SIZE;
    events.truncate(PAGE_SIZE);
    let next = events.last().filter(|_| has_more).map(|event| event.id);
    Ok(workspace_page(
        "task-activity",
        props! {
            events, next,
            "workspaceId" => workspace_id,
            "workspaceName" => workspace.name,
            "showLatest" => query.before.is_some(),
        },
    ))
}

pub(super) async fn record(workspace_id: &str, task_id: &str, auth: &Auth<User>, action: &str) -> laravel::Result<()> {
    let actor_id = if auth_enabled() {
        auth.user().await?.map(|user| user.id)
    } else {
        None
    };
    let captured_at = laravel::now().timestamp();
    db::query!(
        "INSERT INTO task_activity (workspace_id, task_id, actor_id, action, captured_at)
         VALUES ({workspace_id}, {task_id}, {actor_id}, {action}, {captured_at})"
    )
    .insert()
    .await?;
    Ok(())
}
