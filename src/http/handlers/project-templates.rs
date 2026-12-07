use laravel::auth::Auth;
use laravel::http::HeaderMap;
use laravel::model::create;
use laravel::prelude::*;
use laravel::{abort, db};
use serde::Serialize;

use super::workspace::{current_account, lock_workspace, return_to_workspace};
use crate::models::{Project, ProjectSnapshot, ProjectTemplate, ResourceStatus, User, new_id};

#[derive(Serialize, db::FromRow)]
pub(super) struct TemplateSummary {
    id: String,
    name: String,
}

pub(super) async fn index(workspace_id: &str, owner_id: &str) -> laravel::Result<Vec<TemplateSummary>> {
    db::query!(
        "SELECT id, name FROM project_templates
         WHERE workspace_id = {workspace_id} AND owner_id = {owner_id} ORDER BY name, id"
    )
    .select_as::<TemplateSummary>()
    .await
}

pub async fn store(
    auth: Auth<User>,
    headers: HeaderMap,
    Params((workspace_id, project_id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let owner_id = owner_id(&auth).await?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let project = Project::query()
            .filter(
                Project::workspace_id.eq(&workspace_id)
                    & Project::id.eq(&project_id)
                    & Project::status.eq(ResourceStatus::Active),
            )
            .first_or_fail()
            .await?;
        let snapshot = ProjectSnapshot::capture(&project).await?;
        create!(ProjectTemplate {
            id: new_id(),
            workspace_id: &workspace_id,
            owner_id,
            name: project.name,
            snapshot
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn destroy(
    auth: Auth<User>,
    headers: HeaderMap,
    Params((workspace_id, template_id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    let owner_id = owner_id(&auth).await?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        find_owned(&workspace_id, &owner_id, &template_id)
            .await?
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub(super) async fn owner_id(auth: &Auth<User>) -> laravel::Result<String> {
    current_account(auth)
        .await?
        .map(|user| user.id)
        .ok_or_else(|| abort(403))
}

pub(super) async fn find_owned(workspace_id: &str, owner_id: &str, id: &str) -> laravel::Result<ProjectTemplate> {
    ProjectTemplate::query()
        .filter(
            ProjectTemplate::workspace_id.eq(workspace_id)
                & ProjectTemplate::owner_id.eq(owner_id)
                & ProjectTemplate::id.eq(id),
        )
        .first_or_fail()
        .await
}
