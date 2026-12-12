use laravel::http::client;
use laravel::testing::prelude::*;

fn analytics_enabled() -> Application {
    app::testing::configure()
        .with_envs([
            ("PUBLIC_ANALYTICS_ENABLED", "true"),
            ("PUBLIC_ANALYTICS_PRIVACY_URL", "https://example.org/privacy"),
            ("PUBLIC_GA_MEASUREMENT_ID", "G-TEST"),
            ("GA_MEASUREMENT_PROTOCOL_SECRET", "test-secret"),
            ("PUBLIC_UMAMI_SCRIPT_URL", "https://cloud.umami.is/script.js"),
            ("PUBLIC_UMAMI_WEBSITE_ID", "test-website"),
        ])
        .create()
}

fn authentication_enabled() -> Application {
    app::testing::configure().with_env("AUTH_MODE", "true").create()
}

#[laravel::test(app = authentication_enabled)]
async fn analytics_requires_authentication_when_enabled(app: Application) {
    let http = client::fake();
    app.post("/analytics/events")
        .json(json!({ "event": "task_created" }))
        .await
        .assert_unauthorized();
    http.assert_nothing_sent();
}

#[laravel::test]
async fn analytics_limits_requests(app: Application) {
    let http = client::fake();
    for _ in 0..60 {
        app.post("/analytics/events")
            .json(json!({ "event": "task_created" }))
            .await
            .assert_status(204);
    }
    app.post("/analytics/events")
        .json(json!({ "event": "task_created" }))
        .await
        .assert_status(429)
        .assert_header_present("retry-after");
    http.assert_nothing_sent();
}

#[laravel::test]
async fn analytics_disabled_does_not_collect(app: Application) {
    let http = client::fake();
    app.post("/analytics/events")
        .json(json!({ "event": "page_view", "screen": "inbox" }))
        .await
        .assert_status(204);
    http.assert_nothing_sent();
}

#[laravel::test(app = analytics_enabled)]
async fn analytics_rejects_unapproved_payloads(app: Application) {
    let http = client::fake();
    for body in [
        json!({ "event": "other" }),
        json!({ "event": "page_view" }),
        json!({ "event": "task_created", "screen": "today" }),
        json!({ "event": "page_view", "screen": "private-url" }),
        json!({ "event": "page_view", "screen": "inbox", "url": "/secret" }),
    ] {
        app.post("/analytics/events").json(body).await.assert_status(422);
    }
    http.assert_nothing_sent();
}

#[laravel::test(app = analytics_enabled)]
async fn analytics_sends_only_approved_fields(app: Application) {
    let http = client::fake();
    app.post("/analytics/events")
        .json(json!({ "event": "page_view", "screen": "inbox" }))
        .await
        .assert_status(204);
    http.assert_sent_count(2);
    http.assert_sent(|request| {
        request
            .url()
            .starts_with("https://www.google-analytics.com/mp/collect?")
            && request.data()["events"][0]["name"] == "page_view"
            && request.data()["consent"]["ad_user_data"] == "DENIED"
            && request.data()["consent"]["ad_personalization"] == "DENIED"
    });
    http.assert_sent(|request| {
        request.url() == "https://gateway.umami.is/api/send"
            && request.data()["payload"]["website"] == "test-website"
            && request.data()["payload"]["url"] == "/inbox"
            && request.data()["payload"].get("name").is_none()
    });
}

#[laravel::test(app = analytics_enabled)]
async fn analytics_accepts_task_events_without_a_screen(app: Application) {
    let http = client::fake().with("*", client::failed_connection());
    for event in ["task_created", "task_completed"] {
        app.post("/analytics/events")
            .json(json!({ "event": event }))
            .await
            .assert_status(204);
    }
    http.assert_sent_count(4);
    http.assert_sent(|request| {
        request.url() == "https://gateway.umami.is/api/send" && request.data()["payload"]["name"] == "task_completed"
    });
}
