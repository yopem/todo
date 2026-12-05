use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn account_signs_in_and_signs_out(app: Application) {
    let user = User::factory().create().await.unwrap();
    let login = app.get("/login").await;
    login.assert_ok();
    assert_eq!(login.assert_inertia().page().component, "login");

    let session = app
        .post("/login")
        .with_cookies_from(&login)
        .json(json!({"email": user.email.to_uppercase(), "password": "password"}))
        .await;
    session.assert_redirect_to("/");
    app.get("/login")
        .with_cookies_from(&session)
        .await
        .assert_redirect_to("/");

    let logout = app.post("/logout").with_cookies_from(&session).await;
    logout.assert_redirect_to("/login");
    app.get("/login").with_cookies_from(&logout).await.assert_ok();
    app.get("/login").with_cookies_from(&session).await.assert_ok();
}

#[laravel::test]
async fn operator_can_create_an_account_without_passing_a_password_as_an_argument(app: Application) {
    app.command("user:create")
        .expects_question("Name", "Todo member")
        .expects_question("Email", "Member@todo.example")
        .expects_password("Password", "local-test-secret")
        .await
        .assert_successful()
        .assert_output_missing("local-test-secret")
        .assert_error_output_missing("local-test-secret");

    app.post("/login")
        .json(json!({"email": "member@todo.example", "password": "local-test-secret"}))
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn sign_in_rejects_invalid_credentials_and_limits_attempts(app: Application) {
    let user = User::factory().create().await.unwrap();
    for _ in 0..5 {
        app.post("/login")
            .json(json!({"email": user.email, "password": "incorrect"}))
            .await
            .assert_status(422);
    }
    app.post("/login")
        .json(json!({"email": user.email, "password": "password"}))
        .await
        .assert_status(429);
}
