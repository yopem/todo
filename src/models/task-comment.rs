use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct TaskComment {
    pub id: String,
    pub task_id: String,
    pub user_id: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[serde(skip)]
    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl TaskComment {
    pub(crate) fn belongs_to_author(&self, user: &User) -> bool {
        self.user_id == user.id
    }
}
