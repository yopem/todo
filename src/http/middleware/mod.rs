mod inertia;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use inertia::HandleInertiaRequests;

#[middleware]
pub async fn browser_security_headers(request: Request, next: Next) -> Response {
    let is_service_worker = request.path() == "/sw.js";
    let nonce = laravel::str::random(32);
    laravel::view::use_csp_nonce(&nonce);
    let asset_policy = if laravel::config().app.env.is_local() {
        String::new()
    } else {
        format!(
            "; connect-src 'self'; font-src 'self'; frame-src 'self'; img-src 'self' data:; manifest-src 'self'; style-src-elem 'self' 'nonce-{nonce}'"
        )
    };
    let mut response = next
        .run(request)
        .await
        .with_header("x-frame-options", "DENY")
        .with_header(
            "permissions-policy",
            "camera=(), geolocation=(), microphone=(), payment=(), usb=()",
        )
        .with_header(
            "content-security-policy",
            format!(
                "base-uri 'self'; form-action 'self'; frame-ancestors 'none'; object-src 'none'; script-src 'nonce-{nonce}' 'strict-dynamic'; worker-src 'self'{asset_policy}"
            ),
        );

    if !response.headers().contains_key("referrer-policy") {
        response = response.with_header("referrer-policy", "strict-origin-when-cross-origin");
    }

    if is_service_worker {
        return response
            .with_header("cache-control", "no-cache")
            .with_header("service-worker-allowed", "/");
    }
    response
}
