use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;

use super::workspace::{NamedColor, lock_relationship_writes, return_to_workspace};
use crate::models::Label;

pub async fn store(headers: HeaderMap, Valid(input): Valid<NamedColor>) -> laravel::Result<Redirect> {
    let (name, color) = input.new_values()?;
    create!(Label { name, color }).await?;
    Ok(return_to_workspace(&headers, None))
}

pub async fn update(
    headers: HeaderMap,
    Params(id): Params<i64>,
    Valid(input): Valid<NamedColor>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        let mut label = Label::find_or_fail(id).await?;
        let name = input.name.present().unwrap_or(&label.name).clone();
        let color = input.color.present().unwrap_or(&label.color).clone();
        update!(label { name, color }).await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, None))
}

pub async fn destroy(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    Label::find_or_fail(id).await?.delete().await?;
    Ok(return_to_workspace(&headers, Some(&format!("/labels/{id}"))))
}
