use laravel::inertia::{self, Page, props};
use laravel::validation::{Sometimes, invalid};
use laravel::{Result, db};
use serde::Serialize;

use crate::models::{Label, Project, Section, Task};

#[laravel::input]
#[validate(anyone)]
pub struct NamedColor {
    #[validate(required, max_length(255))]
    pub(super) name: Sometimes<String>,
    #[validate(required, max_length(32))]
    pub(super) color: Sometimes<String>,
}

impl NamedColor {
    pub(super) fn new_values(&self) -> Result<(&str, &str)> {
        let Some(name) = self.name.present() else {
            invalid!(name => "Enter a name.");
        };
        Ok((name, self.color.present().map_or("#808080", String::as_str)))
    }
}

#[derive(Serialize)]
struct TaskProp {
    #[serde(flatten)]
    task: Task,
    labels: Vec<i64>,
}

pub async fn index() -> Result<Page> {
    let projects = Project::query().order_by(Project::id.asc()).get().await?;
    let sections = Section::query().order_by(Section::id.asc()).get().await?;
    let labels = Label::query().order_by(Label::id.asc()).get().await?;
    let tasks: Vec<_> = Task::query()
        .with(Task::task_labels)
        .order_by(Task::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|task| {
            let mut labels: Vec<_> = task.task_labels.iter().map(|label| label.id).collect();
            labels.sort_unstable();
            TaskProp { task, labels }
        })
        .collect();

    Ok(inertia::render(
        "workspace",
        props! { projects, sections, labels, tasks },
    ))
}

pub(super) async fn lock_relationship_writes() -> Result<()> {
    // Keep placement checks and writes in order across concurrent requests.
    db::query!("LOCK TABLE projects, sections, tasks, labels IN SHARE ROW EXCLUSIVE MODE")
        .statement()
        .await?;
    Ok(())
}
