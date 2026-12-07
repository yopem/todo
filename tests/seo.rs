use app::models::{User, Workspace};
use laravel::testing::prelude::*;

#[laravel::test]
async fn search_metadata_lists_only_the_public_about_page(app: Application) {
    let user = User::factory().create().await.unwrap();
    let workspace = Workspace::create_with_owner("Test workspace", &user.id).await.unwrap();
    let path = format!("/workspaces/{}", workspace.id);
    let origin = app.config().app.url.trim_end_matches('/');
    let canonical = format!("{origin}/about");

    let about = app.get("/about?source=share").await;
    about.assert_ok();
    let html = about.text();
    assert!(html.contains("<h1>Todo</h1>"));
    assert!(html.contains(r#"<a href="/">Open the task workspace</a>"#));
    assert!(html.contains(&format!(r#"<link rel="canonical" href="{canonical}">"#)));
    assert!(html.contains(&format!(r#"property="og:url" content="{canonical}""#)));
    assert!(html.contains(&format!(r#"property="og:image" content="{origin}/og.png""#)));
    assert!(html.contains(r#"name="description""#));
    let (_, structured_data) = html.split_once(r#"<script type="application/ld+json">"#).unwrap();
    let (structured_data, _) = structured_data.split_once("</script>").unwrap();
    let data: serde_json::Value = serde_json::from_str(structured_data).unwrap();
    assert_eq!(data["@type"], "WebApplication");
    assert_eq!(data["url"], canonical);
    assert_eq!(data["image"], format!("{origin}/og.png"));
    assert!(html.contains(r#"href="/icons/favicon.svg""#));
    assert!(html.contains(r#"href="/icons/apple-touch-icon.png""#));
    assert!(!html.contains("noindex"));

    let sitemap = app.get("/sitemap.xml").await;
    sitemap
        .assert_ok()
        .assert_header("content-type", "application/xml; charset=utf-8");
    let xml = sitemap.text();
    assert!(xml.starts_with("<?xml"));
    assert!(xml.contains(&format!("<loc>{canonical}</loc>")));
    assert_eq!(xml.matches("<loc>").count(), 1);

    let robots = app.get("/robots.txt").await;
    robots
        .assert_ok()
        .assert_header("content-type", "text/plain; charset=utf-8");
    assert!(robots.text().contains(&format!("Sitemap: {origin}/sitemap.xml")));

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
