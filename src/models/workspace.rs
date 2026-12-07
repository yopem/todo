use laravel::db;
use laravel::model::{BelongsToMany, create, model};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde::{Deserialize, Serialize};

use super::{WorkspaceMember, WorkspaceRole};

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
    #[default]
    #[serde(skip)]
    pub restricted: bool,
}

impl Project {
    pub(crate) fn visible_by(project_column: &str, member: Option<&WorkspaceMember>) -> Option<db::Condition> {
        let member = member.filter(|member| member.role == WorkspaceRole::Member)?;
        let grants = db::table("project_members")
            .select(["project_id"])
            .filter(db::col("membership_id").eq(&member.id));
        let projects = db::table("projects")
            .select(["id"])
            .filter(db::col("workspace_id").eq(&member.workspace_id))
            .filter(db::col("restricted").eq(false) | db::col("id").is_in(grants));
        let project = db::col(project_column);
        Some(project.is_null() | db::col(project_column).is_in(projects))
    }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ResourceStatus {
    Active,
    Draft,
    InTrash,
}
