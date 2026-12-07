use laravel::auth::Auth;
use laravel::http::{HeaderMap, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{abort, db};
use serde::Serialize;

use super::workspace::{lock_workspace, return_to_workspace};
use crate::models::{User, WorkspaceMember, WorkspaceRole};

#[laravel::input]
#[validate(anyone)]
pub struct MemberInput {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct MemberSummary {
    user_id: String,
    name: String,
    email: String,
    role: WorkspaceRole,
}

pub(super) async fn index(workspace_id: &str) -> laravel::Result<Vec<MemberSummary>> {
    let memberships = WorkspaceMember::query()
        .filter(WorkspaceMember::workspace_id.eq(workspace_id))
        .get()
        .await?;
    let ids: Vec<_> = memberships.iter().map(|member| member.user_id.clone()).collect();
    let mut roles: std::collections::HashMap<_, _> = memberships
        .into_iter()
        .map(|member| (member.user_id, member.role))
        .collect();
    Ok(User::query()
        .filter(User::id.is_in(ids.as_slice()))
        .order_by(User::name.asc())
        .order_by(User::id.asc())
        .get()
        .await?
        .into_iter()
        .filter_map(|user| {
            Some(MemberSummary {
                user_id: user.id.clone(),
                name: user.name,
                email: user.email,
                role: roles.remove(&user.id)?,
            })
        })
        .collect())
}

pub async fn store(
    auth: Auth<User>,
    headers: HeaderMap,
    Params(workspace_id): Params<String>,
    Valid(input): Valid<MemberInput>,
) -> laravel::Result<Response> {
    db::transaction(async |_| {
        require_owner(&workspace_id, &auth).await?;
        let Some(member) = User::first_where(User::email.eq(&input.email)).await? else {
            invalid!(email => "No account has this email address.");
        };
        if WorkspaceMember::find_for(&workspace_id, &member.id).await?.is_none() {
            create!(WorkspaceMember {
                id: crate::models::new_id(),
                workspace_id: &workspace_id,
                user_id: member.id,
                role: WorkspaceRole::Member,
            })
            .await?;
        }
        Ok(())
    })
    .await?;
    Ok(member_response(&headers, &workspace_id))
}

pub async fn destroy(
    auth: Auth<User>,
    headers: HeaderMap,
    Params((workspace_id, member_id)): Params<(String, String)>,
) -> laravel::Result<Response> {
    db::transaction(async |_| {
        require_owner(&workspace_id, &auth).await?;
        let Some(member) = WorkspaceMember::find_for(&workspace_id, &member_id).await? else {
            return Err(abort(404));
        };
        if member.role == WorkspaceRole::Owner {
            return Err(abort(403));
        }
        member.delete().await?;
        Ok(())
    })
    .await?;
    Ok(member_response(&headers, &workspace_id))
}

async fn require_owner(workspace_id: &str, auth: &Auth<User>) -> laravel::Result<()> {
    if lock_workspace(workspace_id, auth)
        .await?
        .is_some_and(|member| member.role == WorkspaceRole::Member)
    {
        return Err(abort(403));
    }
    Ok(())
}

fn member_response(headers: &HeaderMap, workspace_id: &str) -> Response {
    if headers.contains_key("x-inertia") {
        return_to_workspace(headers, workspace_id, None).into_response()
    } else {
        NoContent.into_response()
    }
}
