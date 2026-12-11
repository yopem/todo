use laravel::testing::prelude::*;
use laravel::time::ToSpan;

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

#[laravel::test]
async fn the_public_api_limits_each_client(app: Application) {
    app.freeze_time();
    for _ in 0..60 {
        app.get("/api/version").await.assert_ok();
    }

    app.get("/api/version")
        .await
        .assert_status(429)
        .assert_header_present("retry-after");
    app.get("/api/version").with_ip([203, 0, 113, 7]).await.assert_ok();

    app.travel(1.minutes());
    app.get("/api/version").await.assert_ok();
}
