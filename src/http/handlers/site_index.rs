use laravel::prelude::*;

pub async fn sitemap() -> impl IntoResponse {
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
     <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n</urlset>\n"
        .with_header("content-type", "application/xml; charset=utf-8")
}
