use laravel::mail::{self, Mailable, Message};
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;
use laravel::{Result, db};

use crate::config::services::auth_enabled;
use crate::models::{User, Workspace};

pub(crate) fn available() -> bool {
    auth_enabled() && laravel::config().mail.default == "sendmail"
}

#[derive(Queueable)]
pub(crate) struct DeliverTaskReminders {}

#[job]
impl DeliverTaskReminders {
    async fn handle(self) -> Result<()> {
        send_due(laravel::now().timestamp()).await
    }
}

#[derive(db::FromRow)]
struct Occurrence {
    workspace_id: String,
    task_id: String,
    user_id: String,
    due_date: String,
    due_time: String,
    minutes_before: i32,
}

pub async fn send_due(now: Timestamp) -> Result<()> {
    if !available() {
        return Ok(());
    }
    let due = db::query!(
        "SELECT occurrence.workspace_id, occurrence.task_id, occurrence.user_id,
                occurrence.due_date, occurrence.due_time, occurrence.minutes_before
         FROM task_email_occurrences occurrence
         JOIN users ON users.id = occurrence.user_id AND users.email_verified_at IS NOT NULL
         WHERE occurrence.send_at BETWEEN GREATEST(occurrence.enabled_at, {now}::timestamptz - interval '24 hours') AND {now}
           AND NOT EXISTS (
               SELECT 1 FROM task_email_attempts attempt
               WHERE (attempt.task_id, attempt.user_id, attempt.due_date, attempt.due_time, attempt.minutes_before) =
                     (occurrence.task_id, occurrence.user_id, occurrence.due_date, occurrence.due_time, occurrence.minutes_before)
           )
         ORDER BY occurrence.send_at, occurrence.task_id, occurrence.user_id, occurrence.minutes_before
         LIMIT 10"
    )
    .select_as::<Occurrence>()
    .await?;
    for occurrence in due {
        occurrence.deliver(now).await?;
    }
    Ok(())
}

impl Occurrence {
    async fn deliver(&self, now: Timestamp) -> Result<()> {
        let Self {
            workspace_id,
            task_id,
            user_id,
            due_date,
            due_time,
            minutes_before,
        } = self;
        let claimed = db::query!(
            "INSERT INTO task_email_attempts (task_id, user_id, due_date, due_time, minutes_before)
             SELECT task_id, user_id, due_date, due_time, minutes_before FROM task_email_occurrences
             WHERE (task_id, user_id, due_date, due_time, minutes_before) =
                   ({task_id}, {user_id}, {due_date}, {due_time}, {minutes_before})
               AND send_at BETWEEN GREATEST(enabled_at, {now}::timestamptz - interval '24 hours') AND {now}
             ON CONFLICT DO NOTHING RETURNING task_id"
        )
        .select_as::<String>()
        .await?;
        if claimed.is_empty() {
            return Ok(());
        }

        // Keep access and the verified address stable until the mail handoff ends.
        db::transaction(async |_| {
            if Workspace::query()
                .filter(Workspace::id.eq(workspace_id))
                .lock_for_update()
                .first()
                .await?
                .is_none()
            {
                return Ok(());
            }
            let Some(user) = User::query()
                .filter(User::id.eq(user_id))
                .lock_for_update()
                .first()
                .await?
            else {
                return Ok(());
            };
            if user.email_verified_at.is_none() {
                return Ok(());
            }
            let title = db::query!(
                "SELECT title FROM task_email_occurrences
                 WHERE (task_id, user_id, due_date, due_time, minutes_before) =
                       ({task_id}, {user_id}, {due_date}, {due_time}, {minutes_before})
                   AND send_at BETWEEN GREATEST(enabled_at, {now}::timestamptz - interval '24 hours') AND {now}"
            )
            .select_as::<String>()
            .await?;
            if let Some(title) = title.into_iter().next()
                && mail::to(&user.email)
                    .send(TaskReminderMail {
                        title,
                        minutes_before: *minutes_before,
                    })
                    .await
                    .is_err()
            {
                tracing::warn!(
                    task_id,
                    user_id,
                    minutes_before,
                    "Task reminder mail handoff failed. The app will not retry."
                );
            }
            Ok(())
        })
        .await
    }
}

pub struct TaskReminderMail {
    title: String,
    minutes_before: i32,
}

impl Mailable for TaskReminderMail {
    fn build(&self) -> Result<Message> {
        let timing = match self.minutes_before {
            0 => "At the scheduled start".into(),
            1 => "1 minute before the scheduled start".into(),
            minutes => format!("{minutes} minutes before the scheduled start"),
        };
        Ok(Message::new()
            .subject("Task reminder")
            .text(format!("{}\n{timing}", self.title)))
    }
}
