mod inspire;
#[path = "provision-workspace.rs"]
mod provision_workspace;
#[path = "sync-calendar.rs"]
mod sync_calendar;
mod user;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
