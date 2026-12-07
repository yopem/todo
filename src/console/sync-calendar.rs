use laravel::console::{Console, command};

use crate::calendar_reconciliation;

/// Sync one workspace with its dedicated CalDAV calendar. Set TODO_CALDAV_PASSWORD in the environment.
#[command("calendar:sync")]
async fn sync_calendar(workspace_id: String, collection_url: String, username: String, console: &mut Console) -> u8 {
    let Ok(password) = std::env::var("TODO_CALDAV_PASSWORD") else {
        console.error("Set TODO_CALDAV_PASSWORD in the environment.");
        return 1;
    };
    match calendar_reconciliation::sync(&workspace_id, &collection_url, &username, &password).await {
        Ok(report) => {
            for (task_id, reason) in &report.conflicts {
                match task_id {
                    Some(id) => console.warn(format!("Task {id}: {reason}")),
                    None => console.warn(*reason),
                }
            }
            console.line(format!(
                "Exported: {}; imported: {}; pushed: {}; pulled: {}; skipped: {}; conflicts: {}",
                report.exported,
                report.imported,
                report.pushed,
                report.pulled,
                report.skipped,
                report.conflicts.len()
            ));
            if report.conflicts.is_empty() { 0 } else { 2 }
        }
        Err(error) => {
            console.error(error.to_string());
            1
        }
    }
}
