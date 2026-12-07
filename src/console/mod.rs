mod inspire;
#[path = "provision-workspace.rs"]
mod provision_workspace;
#[path = "sync-calendar.rs"]
mod sync_calendar;
mod user;

use laravel::schedule::{self, Schedule};

use crate::task_email_reminders::{self, DeliverTaskReminders};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(queue_task_email_reminders).every_minute();
}

async fn queue_task_email_reminders() -> laravel::Result<()> {
    if task_email_reminders::available() {
        DeliverTaskReminders {}.dispatch().await?;
    }
    Ok(())
}
