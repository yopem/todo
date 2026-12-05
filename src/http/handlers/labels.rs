use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::workspace::{NamedColor, lock_workspace, return_to_workspace};
use crate::models::{Label, User};

pub async fn store(
    user: Authenticated<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<i64>,
    Valid(input): Valid<NamedColor>,
) -> laravel::Result<Redirect> {
    let (name, color) = input.new_values()?;
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        create!(Label {
            workspace_id,
            name,
            color
        })
        .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, workspace_id, None))
}

pub async fn update(
    headers: HeaderMap,
    user: Authenticated<User>,
    Params((workspace_id, id)): Params<(i64, i64)>,
    Valid(input): Valid<NamedColor>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        let mut label = Label::query()
            .filter(Label::workspace_id.eq(workspace_id) & Label::id.eq(id))
            .first_or_fail()
            .await?;
        let name = input.name.present().unwrap_or(&label.name).clone();
        let color = input.color.present().unwrap_or(&label.color).clone();
        update!(label { name, color }).await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, workspace_id, None))
}

pub async fn destroy(
    headers: HeaderMap,
    user: Authenticated<User>,
    Params((workspace_id, id)): Params<(i64, i64)>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        Label::query()
            .filter(Label::workspace_id.eq(workspace_id) & Label::id.eq(id))
            .first_or_fail()
            .await?
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(
        &headers,
        workspace_id,
        Some(&format!("/labels/{id}")),
    ))
}
