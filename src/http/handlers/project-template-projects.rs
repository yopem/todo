use laravel::auth::Auth;
use laravel::db;
use laravel::prelude::*;
use laravel::validation::invalid;

use super::project_templates::{find_owned, owner_id};
use super::workspace::lock_workspace;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct TemplateProjectInput {
    #[validate(required, max_length(255))]
    name: String,
}

pub async fn store(
    auth: Auth<User>,
    Params((workspace_id, template_id)): Params<(String, String)>,
    Valid(input): Valid<TemplateProjectInput>,
) -> laravel::Result<Redirect> {
    let owner_id = owner_id(&auth).await?;
    let name = input.name.trim();
    if name.is_empty() {
        invalid!(name => "Enter a project name.");
    }
    let project = db::transaction(async |_| {
        lock_workspace(&workspace_id, &auth).await?;
        let template = find_owned(&workspace_id, &owner_id, &template_id).await?;
        template.snapshot.create_project(&workspace_id, name).await
    })
    .await?;
    Ok(Redirect::to(format!(
        "/workspaces/{workspace_id}/projects/{}",
        project.id
    )))
}
