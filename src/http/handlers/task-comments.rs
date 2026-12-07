use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::{Result, abort, db};
use serde::Serialize;

use super::workspace::{current_account, lock_workspace};
use crate::models::{ResourceStatus, Task, TaskComment, User, new_id};

#[laravel::input(fills = TaskComment)]
#[validate(authenticated)]
struct CommentInput {
    #[validate(required, max_length(5000), not_regex(r"\x00"))]
    body: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CommentProp {
    id: String,
    body: String,
    author_name: String,
    created_at: Timestamp,
    can_manage: bool,
}

pub async fn index(auth: Auth<User>, Params((workspace_id, task_id)): Params<(String, String)>) -> Result<Page> {
    let user = require_comment_account(&auth).await?;
    let task = accessible_task(&workspace_id, &task_id).await?;
    let comments: Vec<_> = TaskComment::query()
        .filter(TaskComment::task_id.eq(&task.id))
        .with(TaskComment::user)
        .order_by(TaskComment::created_at.asc())
        .order_by(TaskComment::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|comment| CommentProp {
            can_manage: comment.belongs_to_author(&user),
            id: comment.id,
            body: comment.body,
            author_name: comment.user.name.clone(),
            created_at: comment.created_at,
        })
        .collect();
    Ok(inertia::render(
        "task-comments",
        props! {
            comments,
            "taskTitle" => task.title,
            "workspacePath" => format!("/workspaces/{workspace_id}"),
            "commentsPath" => comments_path(&workspace_id, &task_id),
        },
    )
    .without_ssr())
}

pub async fn store(
    auth: Auth<User>,
    Params((workspace_id, task_id)): Params<(String, String)>,
    request: Request,
) -> Result<Redirect> {
    let user = require_comment_account(&auth).await?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let task = accessible_task(&workspace_id, &task_id).await?;
        let input: CommentInput = request.validate().await?;
        create!(TaskComment {
            id: new_id(),
            task_id: task.id,
            user_id: user.id,
            ..input
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to(comments_path(&workspace_id, &task_id)))
}

pub async fn update(
    auth: Auth<User>,
    Params((workspace_id, task_id, id)): Params<(String, String, String)>,
    request: Request,
) -> Result<Redirect> {
    let user = require_comment_account(&auth).await?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let mut comment = own_comment(&workspace_id, &task_id, &id, &user).await?;
        let input: CommentInput = request.validate().await?;
        update!(comment { ..input }).await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to(comments_path(&workspace_id, &task_id)))
}

pub async fn destroy(
    auth: Auth<User>,
    Params((workspace_id, task_id, id)): Params<(String, String, String)>,
) -> Result<Redirect> {
    let user = require_comment_account(&auth).await?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        own_comment(&workspace_id, &task_id, &id, &user).await?.delete().await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to(comments_path(&workspace_id, &task_id)))
}

async fn require_comment_account(auth: &Auth<User>) -> Result<User> {
    current_account(auth).await?.ok_or_else(|| abort(404))
}

async fn accessible_task(workspace_id: &str, task_id: &str) -> Result<Task> {
    Task::query()
        .filter(Task::workspace_id.eq(workspace_id) & Task::id.eq(task_id) & Task::status.ne(ResourceStatus::InTrash))
        .first_or_fail()
        .await
}

async fn own_comment(workspace_id: &str, task_id: &str, id: &str, user: &User) -> Result<TaskComment> {
    let task = accessible_task(workspace_id, task_id).await?;
    let comment = TaskComment::query()
        .filter(TaskComment::task_id.eq(&task.id) & TaskComment::id.eq(id))
        .first_or_fail()
        .await?;
    if !comment.belongs_to_author(user) {
        return Err(abort(403));
    }
    Ok(comment)
}

fn comments_path(workspace_id: &str, task_id: &str) -> String {
    format!("/workspaces/{workspace_id}/tasks/{task_id}/comments")
}
