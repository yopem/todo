use laravel::db;
use laravel::model::{BelongsToMany, create, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

#[model]
pub struct Project {
    pub id: String,
    #[default]
    pub status: ResourceStatus,
    #[default]
    #[serde(skip)]
    pub sort_created_at: laravel::time::Timestamp,
    #[serde(skip)]
    pub workspace_id: String,
    pub name: String,
    pub color: String,
}

#[model]
pub struct Section {
    pub id: String,
    #[default]
    pub status: ResourceStatus,
    #[default]
    #[serde(skip)]
    pub sort_created_at: laravel::time::Timestamp,
    #[serde(skip)]
    pub workspace_id: String,
    pub project_id: String,
    pub name: String,
}

#[model]
pub struct Label {
    pub id: String,
    #[default]
    pub status: ResourceStatus,
    #[default]
    #[serde(skip)]
    pub sort_created_at: laravel::time::Timestamp,
    #[serde(skip)]
    pub workspace_id: String,
    pub name: String,
    pub color: String,
}

#[model]
pub struct Task {
    pub id: String,
    #[default]
    pub status: ResourceStatus,
    #[default]
    #[serde(skip)]
    pub sort_created_at: laravel::time::Timestamp,
    #[serde(skip)]
    pub workspace_id: String,
    pub project_id: Option<String>,
    pub section_id: Option<String>,
    pub parent_id: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub duration_minutes: Option<i32>,
    pub reminder_minutes: Option<i32>,
    pub priority: i16,
    pub completed: bool,
    pub recurrence: Option<Recurrence>,
    #[default]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence_pattern: Option<RecurrencePattern>,
    #[default]
    #[serde(skip)]
    pub(crate) recurrence_advanced: bool,

    #[serde(skip)]
    #[belongs_to_many]
    pub task_labels: BelongsToMany<Label>,
}

impl Task {
    pub(crate) fn active_in_workspace(workspace_id: &str) -> db::Condition {
        Task::workspace_id.eq(workspace_id)
            & db::col("id").is_in(
                db::table("active_planner_tasks")
                    .select(["id"])
                    .filter(db::col("workspace_id").eq(workspace_id)),
            )
    }

    pub(crate) async fn sync_labels(&self, labels: Vec<String>) -> laravel::Result<()> {
        let links: Vec<_> = labels
            .into_iter()
            .map(|id| (id, db::values! { workspace_id: &self.workspace_id }))
            .collect();
        self.task_labels().sync(links).await?;
        Ok(())
    }

    pub(crate) fn recurrence_schedule(&self) -> laravel::Result<Option<(Recurrence, Date)>> {
        if let Some(pattern) = &self.recurrence_pattern {
            pattern.validate(self.recurrence)?;
        }
        let Some(recurrence) = self.recurrence else {
            return Ok(None);
        };
        if self.parent_id.is_some() {
            invalid!(recurrence => "Only a top-level task can repeat.");
        }
        let Some(date) = self.due_date.as_deref().and_then(|date| date.parse().ok()) else {
            invalid!(due_date => "Enter a due date for this recurring task.");
        };
        Ok(Some((recurrence, date)))
    }

    pub(crate) async fn create_next_occurrence(&mut self, recurrence: Recurrence, date: Date) -> laravel::Result<()> {
        let pattern = self.recurrence_pattern.as_ref();
        let interval = pattern.map_or(1, |pattern| pattern.interval);
        let weekdays = pattern.and_then(|pattern| pattern.weekdays.as_deref());
        let span = match recurrence {
            Recurrence::Daily => interval.days(),
            Recurrence::Monthly => interval.months(),
            Recurrence::Weekly => {
                let weekday = i32::from(date.weekday().to_monday_one_offset());
                let days = weekdays
                    .into_iter()
                    .flatten()
                    .map(|day| {
                        let offset = day - weekday;
                        if offset > 0 { offset } else { interval * 7 + offset }
                    })
                    .min()
                    .unwrap_or(interval * 7);
                days.days()
            }
        };
        let Ok(next_date) = date.checked_add(span) else {
            invalid!(due_date => "The next due date is out of range.");
        };
        self.load(Task::task_labels).await?;
        let labels: Vec<_> = self.task_labels.iter().map(|label| label.id.clone()).collect();
        let next = create!(Task {
            id: crate::models::new_id(),
            workspace_id: &self.workspace_id,
            project_id: &self.project_id,
            section_id: &self.section_id,
            parent_id: None,
            title: &self.title,
            description: &self.description,
            due_date: Some(next_date.to_string()),
            due_time: &self.due_time,
            duration_minutes: self.duration_minutes,
            reminder_minutes: self.reminder_minutes,
            priority: self.priority,
            completed: false,
            recurrence: Some(recurrence),
            recurrence_pattern: &self.recurrence_pattern,
        })
        .await?;
        next.sync_labels(labels).await?;
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Recurrence {
    Daily,
    Weekly,
    Monthly,
}

#[laravel::input]
#[derive(Clone, Debug, Serialize, db::Json)]
#[serde(deny_unknown_fields)]
pub struct RecurrencePattern {
    interval: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    weekdays: Option<Vec<i32>>,
}

impl RecurrencePattern {
    fn validate(&self, recurrence: Option<Recurrence>) -> laravel::Result<()> {
        if recurrence.is_none() {
            invalid!(recurrence_pattern => "Select a repeat frequency first.");
        }
        if !(1..=999).contains(&self.interval) {
            invalid!(recurrence_pattern => "Enter a repeat interval from 1 to 999.");
        }
        if let Some(days) = &self.weekdays {
            if recurrence != Some(Recurrence::Weekly) {
                invalid!(recurrence_pattern => "Select weekdays only for a weekly repeat.");
            }
            if !(1..=7).contains(&days.len())
                || days
                    .iter()
                    .enumerate()
                    .any(|(index, day)| !(1..=7).contains(day) || days[..index].contains(day))
            {
                invalid!(recurrence_pattern => "Select one or more distinct weekdays, from 1 (Monday) to 7 (Sunday).");
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ResourceStatus {
    Active,
    Draft,
    InTrash,
}
