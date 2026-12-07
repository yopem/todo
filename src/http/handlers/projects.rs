use laravel::auth::Auth;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::resource_trash::{self, Resource, validate_status};
use super::workspace::{NamedColor, lock_workspace, return_to_workspace};
use crate::models::{Project, ResourceStatus, User};

pub async fn store(
    auth: Auth<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<String>,
    Valid(input): Valid<NamedColor>,
) -> laravel::Result<Redirect> {
    validate_status(&input.status)?;
    let (name, color) = input.new_values()?;
    db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        create!(Project {
            id: crate::models::new_id(),
            workspace_id: &workspace_id,
            status: input.status.present().copied().unwrap_or(ResourceStatus::Active),
            name,
            color,
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn update(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, id)): Params<(String, String)>,
    Valid(input): Valid<NamedColor>,
) -> laravel::Result<Redirect> {
    validate_status(&input.status)?;
    db::transaction(async |_| {
        let member = lock_workspace(&workspace_id, &auth).await?;
        let mut project = Project::query()
            .filter(
                Project::workspace_id.eq(&workspace_id)
                    & Project::id.eq(&id)
                    & Project::status.ne(ResourceStatus::InTrash),
            )
            .filter(Project::visible_by("id", member.as_ref()))
            .first_or_fail()
            .await?;
        let name = input.name.present().unwrap_or(&project.name).clone();
        let color = input.color.present().unwrap_or(&project.color).clone();
        let status = input.status.present().copied().unwrap_or(project.status);
        update!(project { name, color, status }).await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn destroy(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    resource_trash::put(Resource::Projects, &workspace_id, &id, &auth).await?;
    Ok(return_to_workspace(
        &headers,
        &workspace_id,
        Some(&format!("/projects/{id}")),
    ))
}
