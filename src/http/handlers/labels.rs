use laravel::auth::Auth;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::resource_trash::{self, Resource, validate_status};
use super::workspace::{NamedColor, lock_workspace, return_to_workspace};
use crate::models::{Label, ResourceStatus, User};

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
        create!(Label {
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
        lock_workspace(&workspace_id, &auth).await?;
        let mut label = Label::query()
            .filter(
                Label::workspace_id.eq(&workspace_id) & Label::id.eq(&id) & Label::status.ne(ResourceStatus::InTrash),
            )
            .first_or_fail()
            .await?;
        let name = input.name.present().unwrap_or(&label.name).clone();
        let color = input.color.present().unwrap_or(&label.color).clone();
        let status = input.status.present().copied().unwrap_or(label.status);
        update!(label { name, color, status }).await?;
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
    resource_trash::put(Resource::Labels, &workspace_id, &id, &auth).await?;
    Ok(return_to_workspace(
        &headers,
        &workspace_id,
        Some(&format!("/labels/{id}")),
    ))
}
