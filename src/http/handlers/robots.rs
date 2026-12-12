use laravel::prelude::*;

pub async fn show() -> Response {
    format!(
        "User-agent: *\nDisallow: /api/\nSitemap: {}/sitemap.xml\n",
        laravel::config().app.url.trim_end_matches('/')
    )
    .with_header("content-type", "text/plain; charset=utf-8")
    .into_response()
}
