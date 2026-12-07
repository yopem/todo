use app::models::{User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test]
async fn private_pages_are_not_indexed_and_have_no_public_sitemap(app: Application) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    let path = format!("/workspaces/{}", workspace.id);
    app.get("/about").await.assert_not_found();
    app.get("/sitemap.xml").await.assert_not_found();

    let robots = app.get("/robots.txt").await;
    robots
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8");
    assert!(robots.text().contains("Disallow: /api/"));
    assert!(!robots.text().contains("Sitemap:"));

    app.get("/signed-out")
        .await
        .assert_ok()
        .assert_see(r#"name="robots" content="noindex, nofollow""#);

    app.get(&path)
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see(r#"name="robots" content="noindex, nofollow""#);
    app.get("/not-a-public-page")
        .await
        .assert_status(404)
        .assert_see("noindex");
    app.get(format!("{path}/calendar.ics"))
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex");
    app.get("/feed.xml").await.assert_status(404);
}

#[laravel::test]
async fn missing_pages_keep_the_http_status_and_response_format(app: Application) {
    let response = app.get("/not-a-page").await;
    response.assert_not_found();
    let page = response.assert_inertia();
    assert_eq!(page.page().component, "error");
    assert_eq!(page.page().props["error"]["status"], 404);

    app.get("/not-a-page")
        .header("Accept", "application/json")
        .await
        .assert_not_found()
        .assert_header("content-type", "application/json");
}
