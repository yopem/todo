mod app;
#[path = "calendar-event.rs"]
pub mod calendar_event;
#[path = "calendar-reconciliation.rs"]
mod calendar_reconciliation;
pub mod calendar_sync;
pub mod config;
mod console;
pub mod events;
pub mod http;
pub mod listeners;
pub mod models;
pub mod routes;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
mod sendmail;
#[path = "task-email-reminders.rs"]
pub mod task_email_reminders;
pub mod testing;

pub use app::{configure, create};
