use laravel::auth::Auth;
use laravel::http::{HeaderMap, Next, Request, middleware};
use laravel::inertia::{self, Page, Props, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};
use laravel::{Result, abort, db};
use serde::Serialize;

use crate::config::services::auth_enabled;
use crate::models::{
    Label, Project, ResourceStatus, Section, Task, User, Workspace, WorkspaceMember, WorkspaceRole, new_id,
};

#[laravel::input]
#[validate(anyone)]
pub struct NamedColor {
    #[validate(required, max_length(255))]
    pub(super) name: Sometimes<String>,
    #[validate(required, max_length(32))]
    pub(super) color: Sometimes<String>,
    pub(super) status: Sometimes<ResourceStatus>,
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
    labels: Vec<String>,
}

#[derive(serde::Deserialize)]
pub struct WorkspaceParams {
    pub workspace_id: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct WorkspaceInput {
    #[validate(required, max_length(255))]
    name: String,
}

#[derive(Serialize)]
struct WorkspaceSummary {
    id: String,
    name: String,
    role: WorkspaceRole,
}

pub async fn home(auth: Auth<User>) -> Result<Redirect> {
    let user = current_account(&auth).await?;
    let workspace = Workspace::for_home(user.as_ref().map(|user| user.id.as_str())).await?;
    Ok(Redirect::to(format!("/workspaces/{}/today", workspace.id)))
}

pub async fn index(auth: Auth<User>) -> Result<Page> {
    let user = current_account(&auth).await?;
    let mut query = Workspace::query()
        .order_by(Workspace::name.asc())
        .order_by(Workspace::id.asc());
    let mut roles = std::collections::HashMap::new();
    if let Some(user) = &user {
        roles = WorkspaceMember::query()
            .filter(WorkspaceMember::user_id.eq(&user.id))
            .get()
            .await?
            .into_iter()
            .map(|member| (member.workspace_id, member.role))
            .collect();
        let ids: Vec<_> = roles.keys().cloned().collect();
        query = query.filter(Workspace::id.is_in(ids.as_slice()));
    }
    let workspaces: Vec<_> = query
        .get()
        .await?
        .into_iter()
        .filter_map(|workspace| {
            let role = if user.is_some() {
                roles.remove(&workspace.id)?
            } else {
                WorkspaceRole::Owner
            };
            Some(WorkspaceSummary {
                id: workspace.id,
                name: workspace.name,
                role,
            })
        })
        .collect();
    Ok(workspace_page(
        "workspaces",
        props! { workspaces, "userName" => user.map(|user| user.name) },
    ))
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<WorkspaceInput>) -> Result<Redirect> {
    let workspace = if let Some(user) = current_account(&auth).await? {
        Workspace::create_with_owner(&input.name, &user.id).await?
    } else {
        create!(Workspace {
            id: new_id(),
            name: input.name.trim()
        })
        .await?
    };
    Ok(Redirect::to(format!("/workspaces/{}", workspace.id)))
}

#[middleware]
pub async fn require_member(
    auth: Auth<User>,
    Params(WorkspaceParams { workspace_id }): Params<WorkspaceParams>,
    request: Request,
    next: Next,
) -> Result<Response> {
    membership(&workspace_id, &auth).await?;
    Ok(next.run(request).await)
}

pub async fn show(auth: Auth<User>, Params(WorkspaceParams { workspace_id }): Params<WorkspaceParams>) -> Result<Page> {
    render_workspace(workspace_id, &auth, None).await
}

pub async fn show_project(auth: Auth<User>, Params((workspace_id, id)): Params<(String, String)>) -> Result<Page> {
    render_workspace(workspace_id, &auth, Some(id)).await
}

async fn render_workspace(workspace_id: String, auth: &Auth<User>, project_id: Option<String>) -> Result<Page> {
    db::transaction(async |_| {
        let (workspace, member) = read_workspace(&workspace_id, auth).await?;
        planner_props(workspace, auth, member, project_id.as_deref()).await
    })
    .await
}

async fn planner_props(
    workspace: Workspace,
    auth: &Auth<User>,
    member: Option<WorkspaceMember>,
    project_id: Option<&str>,
) -> Result<Page> {
    let workspace_id = workspace.id;
    let account_name = if member.is_some() {
        current_account(auth).await?.map(|user| user.name)
    } else {
        None
    };
    let role = member.as_ref().map_or(WorkspaceRole::Owner, |member| member.role);
    let members = if role == WorkspaceRole::Owner {
        super::workspace_members::index(&workspace_id).await?
    } else {
        Vec::new()
    };
    let projects = Project::query()
        .filter(Project::workspace_id.eq(&workspace_id))
        .filter(Project::visible_by("id", member.as_ref()))
        .order_by(Project::sort_created_at.asc())
        .order_by(Project::id.asc())
        .get()
        .await?;
    if member.is_some() && project_id.is_some_and(|id| !projects.iter().any(|project| project.id == id)) {
        return Err(abort(404));
    }
    let project_access = if member
        .as_ref()
        .is_some_and(|member| member.role == WorkspaceRole::Owner)
    {
        super::project_access::index(&workspace_id).await?
    } else {
        Default::default()
    };
    let sections = Section::query()
        .filter(Section::workspace_id.eq(&workspace_id))
        .filter(Project::visible_by("project_id", member.as_ref()))
        .order_by(Section::sort_created_at.asc())
        .order_by(Section::id.asc())
        .get()
        .await?;
    let labels = Label::query()
        .filter(Label::workspace_id.eq(&workspace_id))
        .order_by(Label::sort_created_at.asc())
        .order_by(Label::id.asc())
        .get()
        .await?;
    let tasks: Vec<_> = Task::query()
        .filter(Task::workspace_id.eq(&workspace_id))
        .filter(Project::visible_by("project_id", member.as_ref()))
        .with(Task::task_labels)
        .order_by(Task::sort_created_at.asc())
        .order_by(Task::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|task| {
            let mut labels: Vec<_> = task.task_labels.iter().map(|label| label.id.clone()).collect();
            labels.sort_unstable();
            TaskProp { task, labels }
        })
        .collect();

    let active_task_ids = db::table("active_planner_tasks")
        .filter(db::col("workspace_id").eq(&workspace_id))
        .filter(Project::visible_by("project_id", member.as_ref()))
        .pluck::<String>("id")
        .await?;

    Ok(workspace_page(
        "workspace",
        props! {
            projects, sections, labels, tasks, members,
            "activeTaskIds" => active_task_ids,
            "projectAccess" => project_access,
            "workspaceId" => workspace_id,
            "workspaceName" => workspace.name,
            "accountId" => member.map(|member| member.user_id),
            "accountName" => account_name,
            "role" => role,
        },
    ))
}

fn workspace_page(component: &str, props: Props) -> Page {
    let page = inertia::render(component, props);
    if auth_enabled() { page.without_ssr() } else { page }
}

pub(super) fn return_to_workspace(headers: &HeaderMap, workspace_id: &str, removed: Option<&str>) -> Redirect {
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
        ["", "inbox" | "today" | "upcoming" | "completed" | "drafts" | "trash"]
        | ["", "filters", "priority" | "no-date"] => true,
        ["", "projects" | "labels", id] => id.parse::<nid::Nanoid>().is_ok(),
        ["", "filters", "saved", id] => {
            !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
        }
        _ => false,
    }
}

async fn current_account(auth: &Auth<User>) -> Result<Option<User>> {
    if !auth_enabled() {
        return Ok(None);
    }
    auth.user().await?.map(Some).ok_or_else(|| abort(401))
}

async fn membership(workspace_id: &str, auth: &Auth<User>) -> Result<Option<WorkspaceMember>> {
    let Some(user) = current_account(auth).await? else {
        return Ok(None);
    };
    WorkspaceMember::find_for(workspace_id, &user.id)
        .await?
        .map(Some)
        .ok_or_else(|| abort(404))
}

// Keep access and placement changes out of the transaction that reads planner data.
pub(super) async fn read_workspace(
    workspace_id: &str,
    auth: &Auth<User>,
) -> Result<(Workspace, Option<WorkspaceMember>)> {
    let workspace = Workspace::query()
        .filter(Workspace::id.eq(workspace_id))
        .shared_lock()
        .first_or_fail()
        .await?;
    Ok((workspace, membership(workspace_id, auth).await?))
}

pub(super) async fn lock_workspace(workspace_id: &str, auth: &Auth<User>) -> Result<Option<WorkspaceMember>> {
    Workspace::query()
        .filter(Workspace::id.eq(workspace_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    membership(workspace_id, auth).await
}
