#[path = "saved-filter.rs"]
mod saved_filter;
mod user;
mod workspace;
#[path = "workspace-membership.rs"]
mod workspace_membership;

pub use saved_filter::SavedFilter;
pub use user::{User, UserFactory};
pub use workspace::{Label, Project, Recurrence, ResourceStatus, Section, Task};
pub use workspace_membership::{Workspace, WorkspaceMember, WorkspaceRole};

pub fn new_id() -> String {
    nid::Nanoid::<21, nid::alphabet::Base62Alphabet>::new().to_string()
}
