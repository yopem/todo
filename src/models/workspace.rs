use laravel::model::{BelongsToMany, model};

#[model]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub color: String,
}

#[model]
pub struct Section {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
}

#[model]
pub struct Label {
    pub id: i64,
    pub name: String,
    pub color: String,
}

#[model]
pub struct Task {
    pub id: i64,
    pub project_id: Option<i64>,
    pub section_id: Option<i64>,
    pub parent_id: Option<i64>,
    pub title: String,
    pub description: Option<String>,
    pub due_date: Option<String>,
    pub due_time: Option<String>,
    pub priority: i16,
    pub completed: bool,

    #[serde(skip)]
    #[belongs_to_many]
    pub task_labels: BelongsToMany<Label>,
}
