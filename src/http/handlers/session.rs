use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;

use crate::http::handlers::workspace;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("login", props! {})
}

pub async fn store(auth: Auth<User>, Valid(input): Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&input.email, &input.password).await?;

    Ok(Redirect::intended(workspace::home, ()))
}

pub async fn destroy(_user: Authenticated<User>, auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
