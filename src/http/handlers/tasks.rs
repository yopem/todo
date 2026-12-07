use laravel::auth::Auth;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use super::{
    resource_trash::{self, Resource, validate_status},
    sections::validate_project,
    workspace::{lock_workspace, return_to_workspace},
};
use crate::models::{Label, Recurrence, ResourceStatus, Section, Task, User};

#[laravel::input(fills = Task)]
#[validate(anyone)]
pub struct TaskInput {
    #[validate(required, max_length(255))]
    title: Sometimes<String>,
    #[validate(max_length(10000))]
    description: Sometimes<Option<String>>,
    project_id: Sometimes<Option<String>>,
    section_id: Sometimes<Option<String>>,
    parent_id: Sometimes<Option<String>>,
    #[validate(date)]
    due_date: Sometimes<Option<String>>,
    #[validate(date_format("%H:%M"))]
    due_time: Sometimes<Option<String>>,
    #[validate(min_value(1), max_value(1440))]
    duration_minutes: Sometimes<Option<i32>>,
    #[validate(min_value(0), max_value(10080))]
    reminder_minutes: Sometimes<Option<i32>>,
    #[validate(required, min_value(1), max_value(4))]
    priority: Sometimes<i16>,
    #[validate(required)]
    completed: Sometimes<bool>,
    recurrence: Sometimes<Option<Recurrence>>,
    #[validate(required)]
    repeat_from_completion: Sometimes<bool>,
    #[fill(skip)]
    #[validate(max_length(100))]
    completion_time_zone: Option<String>,
    status: Sometimes<ResourceStatus>,
    #[fill(skip)]
    labels: Sometimes<Vec<String>>,
}

pub async fn store(
    auth: Auth<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<String>,
    Valid(mut input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    validate_status(&input.status)?;
    let Some(title) = input.title.present().cloned() else {
        invalid!(title => "Enter a title.");
    };
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let placement = input.placement(None);
        placement.validate(&workspace_id, None).await?;
        input.validate_schedule_options(None)?;
        input.validate_repeat_anchor(None)?;
        validate_labels(&workspace_id, &mut input.labels).await?;
        let task = create!(Task {
            id: crate::models::new_id(),
            workspace_id: &workspace_id,
            status: input.status.present().copied().unwrap_or(ResourceStatus::Active),
            title,
            description: input.description.present().cloned().flatten(),
            project_id: placement.project_id,
            section_id: placement.section_id,
            parent_id: placement.parent_id,
            due_date: input.due_date.present().cloned().flatten(),
            due_time: input.due_time.present().cloned().flatten(),
            duration_minutes: input.duration_minutes.present().copied().flatten(),
            reminder_minutes: input.reminder_minutes.present().copied().flatten(),
            priority: input.priority.present().copied().unwrap_or(4),
            completed: input.completed.present().copied().unwrap_or(false),
            recurrence: input.recurrence.present().copied().flatten(),
            repeat_from_completion: input.repeat_from_completion.present().copied().unwrap_or(false),
        })
        .await?;
        task.recurrence_schedule()?;
        if let Sometimes::Present(labels) = input.labels {
            task.sync_labels(labels).await?;
        }
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn update(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, id)): Params<(String, String)>,
    Valid(mut input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    validate_status(&input.status)?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let mut task = Task::query()
            .filter(Task::workspace_id.eq(&workspace_id) & Task::id.eq(&id) & Task::status.ne(ResourceStatus::InTrash))
            .first_or_fail()
            .await?;
        let placement = input.placement(Some(&task));
        placement.validate(&workspace_id, Some(&id)).await?;
        input.validate_schedule_options(Some(&task))?;
        input.validate_repeat_anchor(Some(&task))?;
        validate_labels(&workspace_id, &mut input.labels).await?;
        let moved = placement.project_id != task.project_id || placement.section_id != task.section_id;
        let completes = !task.completed && input.completed.present() == Some(&true);
        update!(task { ..&input }).await?;
        let recurrence = task.recurrence_schedule()?;
        if moved {
            placement.move_subtasks(&workspace_id, &id).await?;
        }
        if let Sometimes::Present(labels) = input.labels {
            task.sync_labels(labels).await?;
        }
        if completes
            && task.status == ResourceStatus::Active
            && !task.recurrence_advanced
            && let Some((recurrence, date)) = recurrence
        {
            let anchor = if task.repeat_from_completion {
                let zone = input.completion_time_zone.as_deref().unwrap_or("UTC");
                let Ok(completion) = laravel::now().in_tz(zone) else {
                    invalid!(completion_time_zone => "Select a valid time zone.");
                };
                completion.date()
            } else {
                date
            };
            task.create_next_occurrence(recurrence, anchor).await?;
            update!(task {
                recurrence_advanced: true
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn destroy(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    resource_trash::put(Resource::Tasks, &workspace_id, &id, &auth).await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

impl TaskInput {
    fn validate_schedule_options(&mut self, task: Option<&Task>) -> laravel::Result<()> {
        let has_date = self
            .due_date
            .present()
            .map_or_else(|| task.is_some_and(|task| task.due_date.is_some()), Option::is_some);
        let has_time = self
            .due_time
            .present()
            .map_or_else(|| task.is_some_and(|task| task.due_time.is_some()), Option::is_some);
        if has_date && has_time {
            return Ok(());
        }
        if let Sometimes::Present(Some(_)) = self.duration_minutes {
            invalid!(duration_minutes => "Enter a due date and time to set a duration.");
        }
        if let Sometimes::Present(Some(_)) = self.reminder_minutes {
            invalid!(reminder_minutes => "Enter a due date and time to set a reminder.");
        }
        if let Some(task) = task {
            if task.duration_minutes.is_some() {
                self.duration_minutes = Sometimes::Present(None);
            }
            if task.reminder_minutes.is_some() {
                self.reminder_minutes = Sometimes::Present(None);
            }
        }
        Ok(())
    }

    fn validate_repeat_anchor(&mut self, task: Option<&Task>) -> laravel::Result<()> {
        let recurrence = self
            .recurrence
            .present()
            .copied()
            .unwrap_or_else(|| task.and_then(|task| task.recurrence));
        if recurrence.is_none() {
            if self.repeat_from_completion.present() == Some(&true) {
                invalid!(repeat_from_completion => "Set a repeat before you use the completion date.");
            }
            if task.is_some_and(|task| task.repeat_from_completion) {
                self.repeat_from_completion = Sometimes::Present(false);
            }
        }
        Ok(())
    }

    fn placement(&self, task: Option<&Task>) -> Placement {
        Placement {
            project_id: self
                .project_id
                .present()
                .cloned()
                .unwrap_or_else(|| task.and_then(|task| task.project_id.clone())),
            section_id: self
                .section_id
                .present()
                .cloned()
                .unwrap_or_else(|| task.and_then(|task| task.section_id.clone())),
            parent_id: self
                .parent_id
                .present()
                .cloned()
                .unwrap_or_else(|| task.and_then(|task| task.parent_id.clone())),
        }
    }
}

struct Placement {
    project_id: Option<String>,
    section_id: Option<String>,
    parent_id: Option<String>,
}

impl Placement {
    async fn validate(&self, workspace_id: &str, task_id: Option<&str>) -> laravel::Result<()> {
        if let Some(project_id) = self.project_id.as_deref() {
            validate_project(workspace_id, project_id).await?;
        }
        if let Some(section_id) = self.section_id.as_deref()
            && !Section::first_where(Section::workspace_id.eq(workspace_id) & Section::id.eq(section_id))
                .await?
                .is_some_and(|section| Some(section.project_id.as_str()) == self.project_id.as_deref())
        {
            invalid!(section_id => "Select a section in this project.");
        }
        let mut ancestor_id = self.parent_id.clone();
        while let Some(id) = ancestor_id {
            if Some(id.as_str()) == task_id {
                invalid!(parent_id => "A task cannot be its own ancestor.");
            }
            let Some(ancestor) = Task::first_where(Task::workspace_id.eq(workspace_id) & Task::id.eq(&id)).await?
            else {
                invalid!(parent_id => "Select an existing parent task.");
            };
            if ancestor.project_id != self.project_id || ancestor.section_id != self.section_id {
                invalid!(parent_id => "Select a parent task in the same project and section.");
            }
            ancestor_id = ancestor.parent_id;
        }
        Ok(())
    }

    async fn move_subtasks(&self, workspace_id: &str, id: &str) -> laravel::Result<()> {
        let Self {
            project_id, section_id, ..
        } = self;
        db::query!(
            "WITH RECURSIVE subtasks(id) AS (
                SELECT id FROM tasks WHERE workspace_id = {workspace_id} AND parent_id = {id}
                UNION ALL
                SELECT tasks.id FROM tasks JOIN subtasks ON tasks.parent_id = subtasks.id
                WHERE tasks.workspace_id = {workspace_id}
            )
            UPDATE tasks SET project_id = {project_id}, section_id = {section_id}
            WHERE workspace_id = {workspace_id} AND id IN (SELECT id FROM subtasks)"
        )
        .update()
        .await?;
        Ok(())
    }
}

async fn validate_labels(workspace_id: &str, labels: &mut Sometimes<Vec<String>>) -> laravel::Result<()> {
    if let Sometimes::Present(ids) = labels {
        ids.sort_unstable();
        ids.dedup();
        if !ids.is_empty()
            && Label::query()
                .filter(Label::workspace_id.eq(workspace_id) & Label::id.is_in(ids.as_slice()))
                .count()
                .await?
                != ids.len() as u64
        {
            invalid!(labels => "Select existing labels.");
        }
    }
    Ok(())
}
