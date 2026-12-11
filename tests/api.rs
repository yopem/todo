use laravel::testing::prelude::*;

#[laravel::test]
async fn the_api_reports_laravels_version(app: Application) {
    app.get("/api/version")
        .await
        .assert_ok()
        .assert_json(json!({ "laravel": laravel::VERSION }));
}

#[laravel::test]
async fn the_api_does_not_share_responses_with_other_origins(app: Application) {
    app.get("/api/version")
        .header("origin", "https://other.example")
        .await
        .assert_ok()
        .assert_header_missing("access-control-allow-origin");
}
