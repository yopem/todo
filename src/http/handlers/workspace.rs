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

#[derive(db::FromRow)]
struct EmailReminderPreference {
    task_id: String,
    timezone: String,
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
    let member = membership(&workspace_id, &auth).await?;
    let account = current_account(&auth).await?;
    let can_email_reminders = crate::task_email_reminders::available()
        && account.as_ref().is_some_and(|user| user.email_verified_at.is_some());
    let mut email_reminder_timezones = std::collections::HashMap::new();
    if let Some(user) = &account {
        let user_id = &user.id;
        email_reminder_timezones.extend(
            db::query!(
                "SELECT task_id, timezone FROM task_email_subscriptions
             WHERE workspace_id = {workspace_id} AND user_id = {user_id}"
            )
            .select_as::<EmailReminderPreference>()
            .await?
            .into_iter()
            .map(|preference| (preference.task_id, preference.timezone)),
        );
    }
    let role = member.as_ref().map_or(WorkspaceRole::Owner, |member| member.role);
    let workspace = Workspace::find_or_fail(&workspace_id).await?;
    let members = if role == WorkspaceRole::Owner {
        super::workspace_members::index(&workspace_id).await?
    } else {
        Vec::new()
    };
    let projects = Project::query()
        .filter(Project::workspace_id.eq(&workspace_id))
        .order_by(Project::sort_created_at.asc())
        .order_by(Project::id.asc())
        .get()
        .await?;
    let sections = Section::query()
        .filter(Section::workspace_id.eq(&workspace_id))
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

    let active_task_ids =
        laravel::db::query!("SELECT id FROM active_planner_tasks WHERE workspace_id = {workspace_id}")
            .select_as::<String>()
            .await?;

    Ok(workspace_page(
        "workspace",
        props! {
            projects, sections, labels, tasks, members,
            "activeTaskIds" => active_task_ids,
            "workspaceId" => workspace_id,
            "workspaceName" => workspace.name,
            "accountId" => member.map(|member| member.user_id),
            "accountName" => account.map(|user| user.name),
            "canEmailReminders" => can_email_reminders,
            "emailReminderTimezones" => email_reminder_timezones,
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

pub(super) async fn current_account(auth: &Auth<User>) -> Result<Option<User>> {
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

pub(super) async fn lock_workspace(workspace_id: &str, auth: &Auth<User>) -> Result<WorkspaceRole> {
    Workspace::query()
        .filter(Workspace::id.eq(workspace_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    Ok(membership(workspace_id, auth)
        .await?
        .map_or(WorkspaceRole::Owner, |member| member.role))
}
