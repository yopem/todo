use laravel::auth::Authenticated;
use laravel::http::{HeaderMap, Next, Request, middleware};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use laravel::{Result, abort};
use serde::Serialize;

use crate::models::{Label, Project, Section, Task, User, Workspace, WorkspaceMember, WorkspaceRole};

#[laravel::input]
#[validate(authenticated)]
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

#[derive(serde::Deserialize)]
pub struct WorkspaceParams {
    pub workspace_id: i64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct WorkspaceInput {
    #[validate(required, max_length(255))]
    name: String,
}

#[derive(Serialize)]
struct WorkspaceSummary {
    id: i64,
    name: String,
    role: WorkspaceRole,
}

pub async fn home() -> Redirect {
    Redirect::to("/workspaces")
}

pub async fn index(user: Authenticated<User>) -> Result<Page> {
    let memberships = WorkspaceMember::query()
        .filter(WorkspaceMember::user_id.eq(user.id))
        .get()
        .await?;
    let ids: Vec<_> = memberships.iter().map(|member| member.workspace_id).collect();
    let mut roles: std::collections::HashMap<_, _> = memberships
        .into_iter()
        .map(|member| (member.workspace_id, member.role))
        .collect();
    let workspaces: Vec<_> = Workspace::query()
        .filter(Workspace::id.is_in(ids.as_slice()))
        .order_by(Workspace::name.asc())
        .order_by(Workspace::id.asc())
        .get()
        .await?
        .into_iter()
        .filter_map(|workspace| {
            Some(WorkspaceSummary {
                id: workspace.id,
                name: workspace.name,
                role: roles.remove(&workspace.id)?,
            })
        })
        .collect();
    Ok(inertia::render(
        "workspaces",
        props! { workspaces, "userName" => &user.name },
    ))
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<WorkspaceInput>) -> Result<Redirect> {
    let workspace = Workspace::create_with_owner(&input.name, user.id).await?;
    Ok(Redirect::to(format!("/workspaces/{}", workspace.id)))
}

#[middleware]
pub async fn require_member(
    user: Authenticated<User>,
    Params(WorkspaceParams { workspace_id }): Params<WorkspaceParams>,
    request: Request,
    next: Next,
) -> Result<Response> {
    membership(workspace_id, user.id).await?;
    Ok(next.run(request).await)
}

pub async fn show(
    user: Authenticated<User>,
    Params(WorkspaceParams { workspace_id }): Params<WorkspaceParams>,
) -> Result<Page> {
    let member = membership(workspace_id, user.id).await?;
    let workspace = Workspace::find_or_fail(workspace_id).await?;
    let members = if member.role == WorkspaceRole::Owner {
        super::workspace_members::index(workspace_id).await?
    } else {
        Vec::new()
    };
    let projects = Project::query()
        .filter(Project::workspace_id.eq(workspace_id))
        .order_by(Project::id.asc())
        .get()
        .await?;
    let sections = Section::query()
        .filter(Section::workspace_id.eq(workspace_id))
        .order_by(Section::id.asc())
        .get()
        .await?;
    let labels = Label::query()
        .filter(Label::workspace_id.eq(workspace_id))
        .order_by(Label::id.asc())
        .get()
        .await?;
    let tasks: Vec<_> = Task::query()
        .filter(Task::workspace_id.eq(workspace_id))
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
        props! {
            projects, sections, labels, tasks, members,
            "workspaceId" => workspace_id,
            "workspaceName" => workspace.name,
            "accountId" => member.user_id,
            "role" => member.role,
        },
    ))
}

pub(super) fn return_to_workspace(headers: &HeaderMap, workspace_id: i64, removed: Option<&str>) -> Redirect {
    let base = format!("/workspaces/{workspace_id}");
    let root = laravel::url::to("/");
    let origin = root.trim_end_matches('/');
    let target = headers
        .get("referer")
        .and_then(|value| value.to_str().ok())
        .and_then(|url| url.strip_prefix(origin))
        .filter(|target| {
            let path = target.split('?').next().unwrap_or_default();
            !target.contains('\\')
                && (path == base || path.strip_prefix(&base).is_some_and(is_workspace_view))
                && removed.is_none_or(|removed| path.strip_prefix(&base) != Some(removed))
        });
    Redirect::to(target.unwrap_or(&base))
}

fn is_workspace_view(path: &str) -> bool {
    match path.split('/').collect::<Vec<_>>().as_slice() {
        ["", "inbox" | "today" | "upcoming" | "completed"] | ["", "filters", "priority" | "no-date"] => true,
        ["", "projects" | "labels", id] => id.parse::<i64>().is_ok(),
        ["", "filters", "saved", id] => {
            !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        }
        _ => false,
    }
}

async fn membership(workspace_id: i64, user_id: u64) -> Result<WorkspaceMember> {
    WorkspaceMember::find_for(workspace_id, user_id)
        .await?
        .ok_or_else(|| abort(404))
}

pub(super) async fn lock_workspace(workspace_id: i64, user_id: u64) -> Result<WorkspaceMember> {
    Workspace::query()
        .filter(Workspace::id.eq(workspace_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    membership(workspace_id, user_id).await
}
