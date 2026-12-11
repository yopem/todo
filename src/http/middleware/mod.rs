mod inertia;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use inertia::HandleInertiaRequests;

#[middleware]
pub async fn browser_security_headers(request: Request, next: Next) -> Response {
    let is_service_worker = request.path() == "/sw.js";
    let response = next
        .run(request)
        .await
        .with_header("x-frame-options", "DENY")
        .with_header("referrer-policy", "strict-origin-when-cross-origin")
        .with_header(
            "permissions-policy",
            "camera=(), geolocation=(), microphone=(), payment=(), usb=()",
        )
        .with_header(
            "content-security-policy",
            "base-uri 'self'; frame-ancestors 'none'; object-src 'none'; worker-src 'self'",
        );

    if is_service_worker {
        return response
            .with_header("cache-control", "no-cache")
            .with_header("service-worker-allowed", "/");
    }
    response
}
