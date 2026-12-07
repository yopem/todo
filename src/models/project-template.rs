use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::{create, model, update};
use serde::{Deserialize, Serialize};

use super::{Project, ResourceStatus, Section, Task, new_id};

#[model]
pub(crate) struct ProjectTemplate {
    pub id: String,
    pub workspace_id: String,
    pub owner_id: String,
    pub name: String,
    pub snapshot: ProjectSnapshot,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::Json)]
pub(crate) struct ProjectSnapshot {
    color: String,
    sections: Vec<TemplateSection>,
    tasks: Vec<TemplateTask>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TemplateSection {
    id: String,
    name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TemplateTask {
    id: String,
    section_id: Option<String>,
    parent_id: Option<String>,
    title: String,
    description: Option<String>,
    priority: i16,
}

impl ProjectSnapshot {
    pub(crate) async fn capture(project: &Project) -> laravel::Result<Self> {
        let sections = Section::query()
            .filter(
                Section::workspace_id.eq(&project.workspace_id)
                    & Section::project_id.eq(&project.id)
                    & Section::status.eq(ResourceStatus::Active),
            )
            .order_by(Section::sort_created_at.asc())
            .order_by(Section::id.asc())
            .get()
            .await?;
        let tasks = Task::query()
            .filter(
                Task::active_in_workspace(&project.workspace_id)
                    & Task::project_id.eq(&project.id)
                    & Task::completed.eq(false),
            )
            .order_by(Task::sort_created_at.asc())
            .order_by(Task::id.asc())
            .get()
            .await?;

        let section_ids: HashSet<_> = sections.iter().map(|section| section.id.as_str()).collect();
        let mut children = HashMap::<_, Vec<_>>::new();
        for task in &tasks {
            if task.section_id.as_deref().is_none_or(|id| section_ids.contains(id)) {
                children
                    .entry(task.parent_id.as_deref())
                    .or_default()
                    .push(task.id.as_str());
            }
        }
        let mut included = HashSet::new();
        let mut pending = vec![None];
        while let Some(parent) = pending.pop() {
            if let Some(ids) = children.remove(&parent) {
                included.extend(ids.iter().copied());
                pending.extend(ids.into_iter().map(Some));
            }
        }

        Ok(Self {
            color: project.color.clone(),
            sections: sections
                .into_iter()
                .map(|section| TemplateSection {
                    id: section.id,
                    name: section.name,
                })
                .collect(),
            tasks: tasks
                .iter()
                .filter(|task| included.contains(task.id.as_str()))
                .map(|task| TemplateTask {
                    id: task.id.clone(),
                    section_id: task.section_id.clone(),
                    parent_id: task.parent_id.clone(),
                    title: task.title.clone(),
                    description: task.description.clone(),
                    priority: task.priority,
                })
                .collect(),
        })
    }

    pub(crate) async fn create_project(self, workspace_id: &str, name: &str) -> laravel::Result<Project> {
        let project = create!(Project {
            id: new_id(),
            workspace_id,
            name,
            color: self.color
        })
        .await?;
        let mut section_ids = HashMap::new();
        for section in self.sections {
            let copy = create!(Section {
                id: new_id(),
                workspace_id,
                project_id: &project.id,
                name: section.name
            })
            .await?;
            section_ids.insert(section.id, copy.id);
        }

        let mut task_ids = HashMap::new();
        let mut parent_links = Vec::new();
        for task in self.tasks {
            let section_id = task.section_id.as_ref().map(|id| &section_ids[id]);
            let copy = create!(Task {
                id: new_id(),
                workspace_id,
                project_id: Some(&project.id),
                section_id,
                parent_id: None,
                title: task.title,
                description: task.description,
                priority: task.priority,
                completed: false,
                due_date: None,
                due_time: None,
                duration_minutes: None,
                reminder_minutes: None,
                recurrence: None,
            })
            .await?;
            task_ids.insert(task.id, copy.id.clone());
            if let Some(parent) = task.parent_id {
                parent_links.push((copy, parent));
            }
        }
        // A parent can be newer than its child. Add links after all task IDs exist.
        for (mut task, parent) in parent_links {
            update!(task {
                parent_id: Some(&task_ids[&parent])
            })
            .await?;
        }
        Ok(project)
    }
}
