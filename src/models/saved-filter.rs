use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SavedFilter {
    pub id: String,
    pub workspace_id: String,
    pub user_id: String,
    pub name: String,
    pub expression: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
