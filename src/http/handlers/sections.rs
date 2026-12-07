use laravel::auth::Auth;
use laravel::db;
use laravel::http::HeaderMap;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, invalid};

use super::resource_trash::{self, Resource, validate_status};
use super::workspace::{lock_workspace, return_to_workspace};
use crate::models::{Project, ResourceStatus, Section, User, WorkspaceMember};

#[laravel::input(fills = Section)]
#[validate(anyone)]
pub struct SectionInput {
    #[validate(required, max_length(255))]
    name: Sometimes<String>,
    #[validate(required)]
    project_id: Sometimes<String>,
    status: Sometimes<ResourceStatus>,
}

pub async fn store(
    auth: Auth<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<String>,
    Valid(input): Valid<SectionInput>,
) -> laravel::Result<Redirect> {
    validate_status(&input.status)?;
    let Some(name) = input.name.present() else {
        invalid!(name => "Enter a name.");
    };
    let Some(project_id) = input.project_id.present() else {
        invalid!(project_id => "Select a project.");
    };
    db::transaction(async |_| {
        let member = lock_workspace(&workspace_id, &auth).await?;
        validate_project(&workspace_id, project_id, member.as_ref()).await?;
        create!(Section {
            id: crate::models::new_id(),
            workspace_id: &workspace_id,
            status: input.status.present().copied().unwrap_or(ResourceStatus::Active),
            name,
            project_id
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
    Valid(input): Valid<SectionInput>,
) -> laravel::Result<Redirect> {
    validate_status(&input.status)?;
    db::transaction(async |_| {
        let member = lock_workspace(&workspace_id, &auth).await?;
        let mut section = Section::query()
            .filter(
                Section::workspace_id.eq(&workspace_id)
                    & Section::id.eq(&id)
                    & Section::status.ne(ResourceStatus::InTrash),
            )
            .filter(Project::visible_by("project_id", member.as_ref()))
            .first_or_fail()
            .await?;
        if let Some(project_id) = input.project_id.present()
            && project_id != &section.project_id
        {
            validate_project(&workspace_id, project_id, member.as_ref()).await?;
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
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub async fn destroy(
    headers: HeaderMap,
    auth: Auth<User>,
    Params((workspace_id, id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    resource_trash::put(Resource::Sections, &workspace_id, &id, &auth).await?;
    Ok(return_to_workspace(&headers, &workspace_id, None))
}

pub(super) async fn validate_project(
    workspace_id: &str,
    id: &str,
    member: Option<&WorkspaceMember>,
) -> laravel::Result<()> {
    if !Project::query()
        .filter(Project::workspace_id.eq(workspace_id) & Project::id.eq(id))
        .filter(Project::visible_by("id", member))
        .exists()
        .await?
    {
        invalid!(project_id => "Select an existing project.");
    }
    Ok(())
}
