use laravel::auth::Auth;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::{Result, abort, db};
use serde::Serialize;

use super::workspace::lock_workspace_membership;
use crate::models::{SavedFilter, User, WorkspaceMember, new_id};

#[laravel::input(fills = SavedFilter)]
#[validate(authenticated)]
pub struct FilterInput {
    #[validate(required, max_length(100))]
    name: String,
    #[validate(required, max_length(500))]
    #[fill(column = "expression")]
    query: String,
}

#[derive(Serialize)]
pub(super) struct FilterSummary {
    id: String,
    name: String,
    query: String,
}

pub(super) async fn index(member: &WorkspaceMember) -> Result<Vec<FilterSummary>> {
    Ok(SavedFilter::query()
        .filter(SavedFilter::user_id.eq(&member.user_id) & SavedFilter::workspace_id.eq(&member.workspace_id))
        .order_by(SavedFilter::created_at.asc())
        .order_by(SavedFilter::id.asc())
        .get()
        .await?
        .into_iter()
        .map(|filter| FilterSummary {
            id: format!("filter:{}", filter.id),
            name: filter.name,
            query: filter.expression,
        })
        .collect())
}

pub async fn store(
    auth: Auth<User>,
    Params(workspace_id): Params<String>,
    Valid(input): Valid<FilterInput>,
) -> Result<Redirect> {
    let filter = db::transaction(async |_| {
        let member = lock_workspace_membership(&workspace_id, &auth)
            .await?
            .ok_or_else(|| abort(401))?;
        create!(SavedFilter {
            id: new_id(),
            workspace_id: &workspace_id,
            user_id: member.user_id,
            ..input
        })
        .await
    })
    .await?;
    Ok(filter_view(&workspace_id, &filter.id))
}

pub async fn update(
    auth: Auth<User>,
    Params((workspace_id, id)): Params<(String, String)>,
    Valid(input): Valid<FilterInput>,
) -> Result<Redirect> {
    db::transaction(async |_| {
        let mut filter = locked_filter(&workspace_id, &id, &auth).await?;
        update!(filter { ..input }).await?;
        Ok(())
    })
    .await?;
    Ok(filter_view(&workspace_id, &id))
}

pub async fn destroy(auth: Auth<User>, Params((workspace_id, id)): Params<(String, String)>) -> Result<Redirect> {
    db::transaction(async |_| {
        locked_filter(&workspace_id, &id, &auth).await?.delete().await?;
        Ok(())
    })
    .await?;
    Ok(Redirect::to(format!("/workspaces/{workspace_id}/today")))
}

async fn locked_filter(workspace_id: &str, id: &str, auth: &Auth<User>) -> Result<SavedFilter> {
    let member = lock_workspace_membership(workspace_id, auth)
        .await?
        .ok_or_else(|| abort(401))?;
    SavedFilter::query()
        .filter(
            SavedFilter::user_id.eq(&member.user_id)
                & SavedFilter::workspace_id.eq(workspace_id)
                & SavedFilter::id.eq(id),
        )
        .first_or_fail()
        .await
}

fn filter_view(workspace_id: &str, id: &str) -> Redirect {
    Redirect::to(format!("/workspaces/{workspace_id}/filters/saved/{id}"))
}
