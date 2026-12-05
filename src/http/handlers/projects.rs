use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::workspace::{NamedColor, lock_relationship_writes};
use crate::models::Project;

pub async fn store(Valid(input): Valid<NamedColor>) -> laravel::Result<Redirect> {
    let (name, color) = input.new_values()?;
    create!(Project { name, color }).await?;
    Ok(Redirect::to("/"))
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<NamedColor>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        let mut project = Project::find_or_fail(id).await?;
        let name = input.name.present().unwrap_or(&project.name).clone();
        let color = input.color.present().unwrap_or(&project.color).clone();
        update!(project { name, color }).await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/"))
}

pub async fn destroy(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        Project::find_or_fail(id).await?.delete().await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to("/"))
}
