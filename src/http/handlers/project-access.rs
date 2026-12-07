use std::collections::{HashMap, HashSet};

use laravel::auth::Auth;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::workspace::{lock_workspace, return_to_workspace};
use crate::models::{Project, ResourceStatus, User, WorkspaceMember, WorkspaceRole};

#[laravel::input]
#[validate(anyone)]
pub struct AccessInput {
    restricted: bool,
    member_ids: Vec<String>,
}

pub(super) async fn index(workspace_id: &str) -> laravel::Result<HashMap<String, Vec<String>>> {
    let rows = db::query!(
        "SELECT projects.id, workspace_members.user_id FROM projects
         LEFT JOIN project_members ON project_members.project_id = projects.id
         LEFT JOIN workspace_members ON workspace_members.id = project_members.membership_id
         WHERE projects.workspace_id = {workspace_id} AND projects.restricted"
    )
    .select_as::<(String, Option<String>)>()
    .await?;
    let mut access: HashMap<String, Vec<String>> = HashMap::new();
    for (project_id, user_id) in rows {
        access.entry(project_id).or_default().extend(user_id);
    }
    Ok(access)
}

pub async fn update(
    auth: Auth<User>,
    headers: HeaderMap,
    Params((workspace_id, project_id)): Params<(String, String)>,
    Valid(input): Valid<AccessInput>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        if !lock_workspace(&workspace_id, &auth)
            .await?
            .is_some_and(|member| member.role == WorkspaceRole::Owner)
        {
            return Err(laravel::abort(403));
        }
        let mut project = Project::query()
            .filter(Project::workspace_id.eq(&workspace_id) & Project::id.eq(&project_id))
            .filter(Project::status.eq(ResourceStatus::Active))
            .first_or_fail()
            .await?;
        if !input.restricted && !input.member_ids.is_empty() {
            invalid!(member_ids => "Remove member selections for a shared project.");
        }
        let selected: HashSet<_> = input.member_ids.into_iter().collect();
        let members = WorkspaceMember::query()
            .filter(WorkspaceMember::workspace_id.eq(&workspace_id) & WorkspaceMember::role.eq(WorkspaceRole::Member))
            .filter(WorkspaceMember::user_id.is_in(selected.iter().collect::<Vec<_>>()))
            .get()
            .await?;
        if selected.len() != members.len() {
            invalid!(member_ids => "Select current workspace members.");
        }
        if input.restricted
            && db::table("calendar_sync_connections")
                .filter(db::col("workspace_id").eq(&workspace_id) & db::col("running").eq(true))
                .exists()
                .await?
        {
            invalid!(restricted => "Wait for calendar sync to finish before restricting this project.");
        }
        update!(project {
            restricted: input.restricted
        })
        .await?;
        db::query!("DELETE FROM project_members WHERE workspace_id = {workspace_id} AND project_id = {project_id}")
            .delete()
            .await?;
        for membership in members {
            let membership_id = membership.id;
            db::query!(
                "INSERT INTO project_members (workspace_id, project_id, membership_id)
                 VALUES ({workspace_id}, {project_id}, {membership_id})"
            )
            .insert()
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}
