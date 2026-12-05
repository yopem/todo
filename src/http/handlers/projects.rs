use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::workspace::{NamedColor, lock_relationship_writes, return_to_workspace};
use crate::models::Project;

pub async fn store(headers: HeaderMap, Valid(input): Valid<NamedColor>) -> laravel::Result<Redirect> {
    let (name, color) = input.new_values()?;
    create!(Project { name, color }).await?;
    Ok(return_to_workspace(&headers, None))
}

pub async fn update(
    headers: HeaderMap,
    Params(id): Params<i64>,
    Valid(input): Valid<NamedColor>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        let mut project = Project::find_or_fail(id).await?;
        let name = input.name.present().unwrap_or(&project.name).clone();
        let color = input.color.present().unwrap_or(&project.color).clone();
        update!(project { name, color }).await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, None))
}

pub async fn destroy(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        Project::find_or_fail(id).await?.delete().await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, Some(&format!("/projects/{id}"))))
}
