use laravel::auth::Authenticated;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::{abort, db};

use crate::models::{User, Workspace, WorkspaceMember, WorkspaceRole};

#[laravel::input]
#[validate(authenticated)]
pub struct MemberInput {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn store(
    user: Authenticated<User>,
    Params(workspace_id): Params<i64>,
    Valid(input): Valid<MemberInput>,
) -> laravel::Result<NoContent> {
    db::transaction(async |_| {
        require_owner(workspace_id, user.id).await?;
        let Some(member) = User::first_where(User::email.eq(&input.email)).await? else {
            invalid!(email => "No account has this email address.");
        };
        if WorkspaceMember::find_for(workspace_id, member.id).await?.is_none() {
            create!(WorkspaceMember {
                workspace_id,
                user_id: member.id,
                role: WorkspaceRole::Member,
            })
            .await?;
        }
        Ok(NoContent)
    })
    .await
}

pub async fn destroy(
    user: Authenticated<User>,
    Params((workspace_id, member_id)): Params<(i64, u64)>,
) -> laravel::Result<NoContent> {
    db::transaction(async |_| {
        require_owner(workspace_id, user.id).await?;
        let Some(member) = WorkspaceMember::find_for(workspace_id, member_id).await? else {
            return Err(abort(404).into());
        };
        if member.role == WorkspaceRole::Owner {
            return Err(abort(403).into());
        }
        member.delete().await?;
        Ok(NoContent)
    })
    .await
}

async fn require_owner(workspace_id: i64, user_id: u64) -> laravel::Result<()> {
    Workspace::query()
        .filter(Workspace::id.eq(workspace_id))
        .lock_for_update()
        .first_or_fail()
        .await?;
    let Some(membership) = WorkspaceMember::find_for(workspace_id, user_id).await? else {
        return Err(abort(404).into());
    };
    if membership.role != WorkspaceRole::Owner {
        return Err(abort(403).into());
    }
    Ok(())
}
