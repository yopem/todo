use laravel::testing::prelude::*;

#[laravel::test]
async fn public_responses_have_security_headers(app: Application) {
    for (path, status) in [("/signed-out", 200), ("/api/not-found", 404)] {
        let response = app.get(path).await;
        response
            .assert_status(status)
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("x-frame-options", "DENY")
            .assert_header("referrer-policy", "strict-origin-when-cross-origin")
            .assert_header(
                "permissions-policy",
                "camera=(), geolocation=(), microphone=(), payment=(), usb=()",
            );
        let policy = response.header("content-security-policy").unwrap();
        for directive in [
            "base-uri 'self'",
            "frame-ancestors 'none'",
            "object-src 'none'",
            "worker-src 'self'",
            "form-action 'self'",
            "connect-src 'self'",
        ] {
            assert!(policy.split("; ").any(|item| item == directive), "{policy}");
        }
        assert!(!policy.contains("'unsafe-inline'"));
        assert!(!policy.contains("'unsafe-eval'"));
    }
}

#[laravel::test]
async fn csp_nonce_matches_html_and_changes_per_request(app: Application) {
    let home = app.get("/").await;
    let path = home.header("location").unwrap();
    let first = app.get(path).await;
    let second = app.get(path).await;
    first.assert_ok();
    second.assert_ok();
    let nonce = |policy: &str| {
        policy
            .split("'nonce-")
            .nth(1)
            .unwrap()
            .split('\'')
            .next()
            .unwrap()
            .to_owned()
    };
    let first_nonce = nonce(first.header("content-security-policy").unwrap());
    let second_nonce = nonce(second.header("content-security-policy").unwrap());
    assert_ne!(first_nonce, second_nonce);
    assert!(first_nonce.len() >= 32);
    assert!(
        first
            .header("content-security-policy")
            .unwrap()
            .contains(&format!("style-src-elem 'self' 'nonce-{first_nonce}'"))
    );
    assert!(
        first
            .text()
            .contains(&format!("<meta property=\"csp-nonce\" nonce=\"{first_nonce}\">"))
    );
    assert!(
        second
            .text()
            .contains(&format!("<meta property=\"csp-nonce\" nonce=\"{second_nonce}\">"))
    );
}
