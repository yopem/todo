use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn guests_must_sign_in_before_opening_the_workspace_list(app: Application) {
    app.get("/").await.assert_redirect_to("/auth/login");
}
