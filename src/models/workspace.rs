use laravel::db;
use laravel::model::{BelongsToMany, create, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

#[model]
pub struct Project {
    pub id: i64,
    #[serde(skip)]
    pub workspace_id: i64,
    pub name: String,
    pub color: String,
}

#[model]
pub struct Section {
    pub id: i64,
    #[serde(skip)]
    pub workspace_id: i64,
    pub project_id: i64,
    pub name: String,
}

#[model]
pub struct Label {
    pub id: i64,
    #[serde(skip)]
    pub workspace_id: i64,
    pub name: String,
    pub color: String,
}

#[model]
pub struct Task {
    pub id: i64,
    #[serde(skip)]
    pub workspace_id: i64,
    pub project_id: Option<i64>,
    pub section_id: Option<i64>,
    pub parent_id: Option<i64>,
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
    #[serde(skip)]
    pub(crate) recurrence_advanced: bool,

    #[serde(skip)]
    #[belongs_to_many]
    pub task_labels: BelongsToMany<Label>,
}

impl Task {
    pub(crate) async fn sync_labels(&self, labels: Vec<i64>) -> laravel::Result<()> {
        let links: Vec<_> = labels
            .into_iter()
            .map(|id| (id, db::values! { workspace_id: self.workspace_id }))
            .collect();
        self.task_labels().sync(links).await?;
        Ok(())
    }

    pub(crate) fn recurrence_schedule(&self) -> laravel::Result<Option<(Recurrence, Date)>> {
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
        let interval = match recurrence {
            Recurrence::Daily => 1.day(),
            Recurrence::Weekly => 1.week(),
            Recurrence::Monthly => 1.month(),
        };
        let Ok(next_date) = date.checked_add(interval) else {
            invalid!(due_date => "The next due date is out of range.");
        };
        self.load(Task::task_labels).await?;
        let labels: Vec<_> = self.task_labels.iter().map(|label| label.id).collect();
        let next = create!(Task {
            workspace_id: self.workspace_id,
            project_id: self.project_id,
            section_id: self.section_id,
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
