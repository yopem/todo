use laravel::auth::Authenticated;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use super::workspace::{lock_workspace, return_to_workspace};
use crate::models::{Project, Section, User};

#[laravel::input(fills = Section)]
#[validate(authenticated)]
pub struct SectionInput {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(required)]
    project_id: Sometimes<i64>,
}

pub async fn store(
    user: Authenticated<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<i64>,
    Valid(input): Valid<SectionInput>,
) -> laravel::Result<Redirect> {
    let Some(name) = input.name.present() else {
        invalid!(name => "Enter a name.");
    };
    let Some(&project_id) = input.project_id.present() else {
        invalid!(project_id => "Select a project.");
    };
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        validate_project(workspace_id, project_id).await?;
        create!(Section {
            workspace_id,
            name,
            project_id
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
    Valid(input): Valid<SectionInput>,
) -> laravel::Result<Redirect> {
    db::transaction(async |_| {
        lock_workspace(workspace_id, user.id).await?;
        let mut section = Section::query()
            .filter(Section::workspace_id.eq(workspace_id) & Section::id.eq(id))
            .first_or_fail()
            .await?;
        if let Some(&project_id) = input.project_id.present()
            && project_id != section.project_id
        {
            validate_project(workspace_id, project_id).await?;
            db::query!(
                "UPDATE tasks SET project_id = {project_id} WHERE workspace_id = {workspace_id} AND section_id = {id}"
            )
            .update()
            .await?;
        }
        update!(section { ..input }).await?;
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
        Section::query()
            .filter(Section::workspace_id.eq(workspace_id) & Section::id.eq(id))
            .first_or_fail()
            .await?
            .delete()
            .await?;
        Ok(())
    })
    .await?;
    Ok(return_to_workspace(&headers, workspace_id, None))
}

pub(super) async fn validate_project(workspace_id: i64, id: i64) -> laravel::Result<()> {
    if Project::first_where(Project::workspace_id.eq(workspace_id) & Project::id.eq(id))
        .await?
        .is_none()
    {
        invalid!(project_id => "Select an existing project.");
    }
    Ok(())
}
