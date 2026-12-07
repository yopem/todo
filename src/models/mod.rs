#[path = "task-comment.rs"]
mod task_comment;
mod user;
mod workspace;
#[path = "workspace-membership.rs"]
mod workspace_membership;

pub use task_comment::TaskComment;
pub use user::{User, UserFactory};
pub use workspace::{Label, Project, Recurrence, ResourceStatus, Section, Task};
pub use workspace_membership::{Workspace, WorkspaceMember, WorkspaceRole};

pub fn new_id() -> String {
    nid::Nanoid::<21, nid::alphabet::Base62Alphabet>::new().to_string()
}
