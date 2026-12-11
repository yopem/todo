use laravel::testing::prelude::*;

#[laravel::test]
async fn public_responses_have_security_headers(app: Application) {
    for (path, status) in [("/signed-out", 200), ("/api/not-found", 404)] {
        app.get(path)
            .await
            .assert_status(status)
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("x-frame-options", "DENY")
            .assert_header("referrer-policy", "strict-origin-when-cross-origin")
            .assert_header(
                "permissions-policy",
                "camera=(), geolocation=(), microphone=(), payment=(), usb=()",
            )
            .assert_header(
                "content-security-policy",
                "base-uri 'self'; frame-ancestors 'none'; object-src 'none'; worker-src 'self'",
            );
    }
}
