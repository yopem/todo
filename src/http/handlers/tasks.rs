use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use super::{
    sections::validate_project,
    workspace::{lock_workspace, return_to_workspace},
};
use crate::models::{Label, Recurrence, Section, Task, User};

#[laravel::input(fills = Task)]
#[validate(authenticated)]
pub struct TaskInput {
    #[validate(required, max_length(255))]
    title: Sometimes<String>,
    #[validate(max_length(10000))]
    description: Sometimes<Option<String>>,
    project_id: Sometimes<Option<i64>>,
    section_id: Sometimes<Option<i64>>,
    parent_id: Sometimes<Option<i64>>,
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
    #[fill(skip)]
    labels: Sometimes<Vec<i64>>,
}

pub async fn store(
    user: Authenticated<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<i64>,
    Valid(mut input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    let Some(title) = input.title.present().cloned() else {
        invalid!(title => "Enter a title.");
    };
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        let placement = input.placement(None);
        placement.validate(workspace_id, None).await?;
        input.validate_schedule_options(None)?;
        validate_labels(workspace_id, &mut input.labels).await?;
        let task = create!(Task {
            workspace_id,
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
        })
        .await?;
        task.recurrence_schedule()?;
        if let Sometimes::Present(labels) = input.labels {
            task.sync_labels(labels).await?;
        }
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, workspace_id, None))
}

pub async fn update(
    headers: HeaderMap,
    user: Authenticated<User>,
    Params((workspace_id, id)): Params<(i64, i64)>,
    Valid(mut input): Valid<TaskInput>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        let mut task = Task::query()
            .filter(Task::workspace_id.eq(workspace_id) & Task::id.eq(id))
            .first_or_fail()
            .await?;
        let placement = input.placement(Some(&task));
        placement.validate(workspace_id, Some(id)).await?;
        input.validate_schedule_options(Some(&task))?;
        validate_labels(workspace_id, &mut input.labels).await?;
        let moved = placement.project_id != task.project_id || placement.section_id != task.section_id;
        let completes = !task.completed && input.completed.present() == Some(&true);
        update!(task { ..&input }).await?;
        let recurrence = task.recurrence_schedule()?;
        if moved {
            placement.move_subtasks(workspace_id, id).await?;
        }
        if let Sometimes::Present(labels) = input.labels {
            task.sync_labels(labels).await?;
        }
        if completes
            && !task.recurrence_advanced
            && let Some((recurrence, date)) = recurrence
        {
            task.create_next_occurrence(recurrence, date).await?;
            update!(task {
                recurrence_advanced: true
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, workspace_id, None))
}

pub async fn destroy(
    headers: HeaderMap,
    user: Authenticated<User>,
    Params((workspace_id, id)): Params<(i64, i64)>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        Task::query()
            .filter(Task::workspace_id.eq(workspace_id) & Task::id.eq(id))
            .first_or_fail()
            .await?
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, workspace_id, None))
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

    fn placement(&self, task: Option<&Task>) -> Placement {
        Placement {
            project_id: self
                .project_id
                .present()
                .copied()
                .unwrap_or_else(|| task.and_then(|task| task.project_id)),
            section_id: self
                .section_id
                .present()
                .copied()
                .unwrap_or_else(|| task.and_then(|task| task.section_id)),
            parent_id: self
                .parent_id
                .present()
                .copied()
                .unwrap_or_else(|| task.and_then(|task| task.parent_id)),
        }
    }
}

struct Placement {
    project_id: Option<i64>,
    section_id: Option<i64>,
    parent_id: Option<i64>,
}

impl Placement {
    async fn validate(&self, workspace_id: i64, task_id: Option<i64>) -> laravel::Result<()> {
        if let Some(project_id) = self.project_id {
            validate_project(workspace_id, project_id).await?;
        }
        if let Some(section_id) = self.section_id
            && !Section::first_where(Section::workspace_id.eq(workspace_id) & Section::id.eq(section_id))
                .await?
                .is_some_and(|section| Some(section.project_id) == self.project_id)
        {
            invalid!(section_id => "Select a section in this project.");
        }
        let mut ancestor_id = self.parent_id;
        while let Some(id) = ancestor_id {
            if Some(id) == task_id {
                invalid!(parent_id => "A task cannot be its own ancestor.");
            }
            let Some(ancestor) = Task::first_where(Task::workspace_id.eq(workspace_id) & Task::id.eq(id)).await? else {
                invalid!(parent_id => "Select an existing parent task.");
            };
            if ancestor.project_id != self.project_id || ancestor.section_id != self.section_id {
                invalid!(parent_id => "Select a parent task in the same project and section.");
            }
            ancestor_id = ancestor.parent_id;
        }
        Ok(())
    }

    async fn move_subtasks(&self, workspace_id: i64, id: i64) -> laravel::Result<()> {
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

async fn validate_labels(workspace_id: i64, labels: &mut Sometimes<Vec<i64>>) -> laravel::Result<()> {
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
