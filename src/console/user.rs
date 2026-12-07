use laravel::console::{Console, command};
use laravel::db;
use laravel::model::create;
use laravel::validation::Validate;

use crate::models::{User, Workspace};

#[derive(Validate)]
struct Account {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
}

#[command("user:create")]
async fn create_user(console: &mut Console) -> laravel::Result<()> {
    let name = console.ask("Name").required(true).await?;
    let email = console.ask("Email").required(true).await?;
    let account = Account {
        name: name.trim().to_owned(),
        email: email.trim().to_lowercase(),
    };
    account.validate().await?;

    let password = console
        .password("Password")
        .required(true)
        .validate(|value: &String| {
            if (12..=72).contains(&value.len()) {
                Ok(())
            } else {
                Err("Use a password from 12 to 72 bytes long.")
            }
        })
        .await?;

    db::transaction(async |_| {
        let user = create!(User {
            id: crate::models::new_id(),
            name: &account.name,
            email: &account.email,
            password: &password,
        })
        .await?;
        Workspace::create_with_owner("Personal", &user.id).await?;
        Ok(())
    })
    .await?;

    console.success("Account created.");

    Ok(())
}
