use laravel::auth::Auth;
use laravel::http::HeaderMap;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{Result, abort, db};

use super::workspace::{current_account, lock_workspace, return_to_workspace};
use crate::models::{Task, User};
use crate::task_email_reminders;

#[laravel::input]
#[validate(anyone)]
pub struct SubscriptionInput {
    #[validate(required, max_length(100))]
    timezone: String,
}

pub async fn store(
    auth: Auth<User>,
    headers: HeaderMap,
    Params((workspace_id, task_id)): Params<(String, String)>,
    Valid(input): Valid<SubscriptionInput>,
) -> Result<Redirect> {
    let user = current_account(&auth).await?.ok_or_else(|| abort(401))?;
    if user.email_verified_at.is_none() {
        return Err(abort(403));
    }
    if !task_email_reminders::available() {
        return Err(abort(503));
    }
    let timezone = input.timezone;
    let user_id = user.id;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let task = Task::query()
            .filter(Task::active_in_workspace(&workspace_id) & Task::id.eq(&task_id))
            .first_or_fail()
            .await?;
        if task.completed || task.due_date.is_none() || task.due_time.is_none() || task.reminder_offsets.0.is_empty() {
            invalid!(timezone => "Add a date, time, and reminder to an open task first.");
        }
        if db::query!("SELECT name FROM pg_timezone_names WHERE name = {timezone}")
            .select_as::<String>()
            .await?
            .is_empty()
        {
            invalid!(timezone => "Select a valid time zone.");
        }
        let now = laravel::now().timestamp();
        db::query!(
            "INSERT INTO task_email_subscriptions (workspace_id, task_id, user_id, timezone, enabled_at)
             VALUES ({workspace_id}, {task_id}, {user_id}, {timezone}, {now})
             ON CONFLICT DO NOTHING"
        )
        .insert()
        .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn destroy(
    auth: Auth<User>,
    headers: HeaderMap,
    Params((workspace_id, task_id)): Params<(String, String)>,
) -> Result<Redirect> {
    let user_id = current_account(&auth).await?.ok_or_else(|| abort(401))?.id;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        db::query!(
            "DELETE FROM task_email_subscriptions
             WHERE workspace_id = {workspace_id} AND task_id = {task_id} AND user_id = {user_id}"
        )
        .delete()
        .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}
