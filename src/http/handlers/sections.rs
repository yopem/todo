use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use super::workspace::{lock_relationship_writes, return_to_workspace};
use crate::models::{Project, Section};

#[laravel::input(fills = Section)]
#[validate(anyone)]
pub struct SectionInput {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(required)]
    project_id: Sometimes<i64>,
}

pub async fn store(headers: HeaderMap, Valid(input): Valid<SectionInput>) -> laravel::Result<Redirect> {
    let Some(name) = input.name.present() else {
        invalid!(name => "Enter a name.");
    };
    let Some(&project_id) = input.project_id.present() else {
        invalid!(project_id => "Select a project.");
    };
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        validate_project(project_id).await?;
        create!(Section { name, project_id }).await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, None))
}

pub async fn update(
    headers: HeaderMap,
    Params(id): Params<i64>,
    Valid(input): Valid<SectionInput>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        let mut section = Section::find_or_fail(id).await?;
        if let Some(&project_id) = input.project_id.present()
            && project_id != section.project_id
        {
            validate_project(project_id).await?;
            db::query!("UPDATE tasks SET project_id = {project_id} WHERE section_id = {id}")
                .update()
                .await?;
        }
        update!(section { ..input }).await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, None))
}

pub async fn destroy(headers: HeaderMap, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_relationship_writes().await?;
        Section::find_or_fail(id).await?.delete().await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, None))
}

pub(super) async fn validate_project(id: i64) -> laravel::Result<()> {
    if Project::find(id).await?.is_none() {
        invalid!(project_id => "Select an existing project.");
    }
    Ok(())
}
