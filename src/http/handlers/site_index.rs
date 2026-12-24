use laravel::prelude::*;

use crate::config::services::auth_enabled;

pub async fn sitemap() -> impl IntoResponse {
    let mut sitemap = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    if auth_enabled() {
        let config = laravel::config();
        let origin = config.app.url.trim_end_matches('/');
        sitemap.push_str(&format!("<url><loc>{origin}/</loc></url>\n"));
    }
    sitemap.push_str("</urlset>\n");
    sitemap.with_header("content-type", "application/xml; charset=utf-8")
}
