use app::models::{User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test(app = app::testing::authenticated)]
async fn sitemap_lists_only_the_public_landing_page(app: Application) {
    let sitemap = app.get("/sitemap.xml").await;
    sitemap.assert_ok();
    let origin = laravel::config().app.url.trim_end_matches('/').to_owned();
    assert!(sitemap.text().contains(&format!("<loc>{origin}/</loc>")));
    assert_eq!(sitemap.text().matches("<loc>").count(), 1);
}

#[laravel::test]
async fn private_pages_are_not_indexed_or_listed_in_the_sitemap(app: Application) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    let path = format!("/workspaces/{}", workspace.id);
    app.get("/about").await.assert_not_found();
    app.get("/sitemap.xml")
        .await
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8")
        .assert_see("<urlset")
        .assert_dont_see("<loc>");

    let robots = app.get("/robots.txt").await;
    robots
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8");
    assert!(robots.text().contains("Disallow: /api/"));
    assert!(robots.text().contains("/sitemap.xml"));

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

    app.post("/not-a-page").await.assert_not_found();

    app.get("/not-a-page")
        .header("Accept", "application/json")
        .await
        .assert_not_found()
        .assert_header("content-type", "application/json");
}
