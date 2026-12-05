use laravel::prelude::*;

pub async fn show() -> Response {
    view("sitemap", data! { about_url => public_url("/about") })
        .with_header("content-type", "application/xml; charset=utf-8")
        .into_response()
}

pub async fn robots() -> Response {
    format!(
        "User-agent: *\nDisallow: /api/\nSitemap: {}\n",
        public_url("/sitemap.xml")
    )
    .with_header("content-type", "text/plain; charset=utf-8")
    .into_response()
}

pub async fn about() -> laravel::view::View {
    view(
        "about",
        data! { canonical => public_url("/about"), image_url => public_url("/og.png") },
    )
}

fn public_url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url.trim_end_matches('/'))
}
