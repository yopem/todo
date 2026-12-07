use laravel::prelude::*;

pub async fn show() -> Response {
    "User-agent: *\nDisallow: /api/\n"
        .with_header("content-type", "text/plain; charset=utf-8")
        .into_response()
}
