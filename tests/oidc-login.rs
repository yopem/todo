use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use app::models::{User, Workspace, WorkspaceMember, WorkspaceRole};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use openidconnect::core::{CoreIdToken, CoreIdTokenClaims, CoreJwsSigningAlgorithm, CoreRsaPrivateSigningKey};
use openidconnect::url::{Url, form_urlencoded};
use openidconnect::{
    Audience, EmptyAdditionalClaims, EndUserEmail, EndUserName, IssuerUrl, JsonWebKeyId, LocalizedClaim, Nonce,
    PkceCodeChallenge, PkceCodeVerifier, PrivateSigningKey, StandardClaims, SubjectIdentifier,
};

const CALLBACK: &str = "https://todo.test/auth/callback";
const CLIENT_ID: &str = "todo-test";
const EMAIL: &str = "oidc-test@todo.example";
const NAME: &str = "Todo Privacy User";

static ISSUER: OnceLock<String> = OnceLock::new();
static NONCES_BY_CHALLENGE: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn application() -> Application {
    let issuer = ISSUER.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let issuer = format!("http://{}", listener.local_addr().unwrap());
        let server_issuer = issuer.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                serve(stream.unwrap(), &server_issuer);
            }
        });
        issuer
    });
    app::testing::configure()
        .with_envs([
            ("APP_URL", "https://todo.test"),
            ("AUTH_MODE", "true"),
            ("OIDC_ISSUER_URL", issuer.as_str()),
            ("OIDC_CLIENTS_CLIENT_ID", CLIENT_ID),
            ("OIDC_CLIENTS_CLIENT_SECRET", "oidc-test"),
            ("OIDC_REDIRECT_URI", CALLBACK),
        ])
        .create()
}

#[laravel::test(app = application)]
async fn oidc_sign_in_verifies_the_callback_and_rotates_the_local_session(app: Application) {
    let intended = "/workspaces?from=deep-link";
    let guest = app.get(intended).await;
    guest.assert_redirect_to("/auth/login");
    let start = app.get("/auth/login").with_cookies_from(&guest).await;
    let state = authorization(&start);
    let callback = format!("/auth/callback?code=valid&state={state}&return_to=//outside.example");
    app.get(&callback)
        .await
        .assert_status(400)
        .assert_header("cache-control", "no-store")
        .assert_header("referrer-policy", "no-referrer")
        .assert_see("Could not sign in with Accounts.")
        .assert_see(r#"href="/auth/login">Try again</a>"#);
    app.get("/auth/callback?code=valid&state=wrong")
        .with_cookies_from(&start)
        .await
        .assert_status(400);
    let signed_in = app.get(&callback).with_cookies_from(&start).await;
    let user = User::first_where(User::email.eq(EMAIL)).await.unwrap().unwrap();
    assert_eq!(user.name, NAME);
    let memberships = WorkspaceMember::query()
        .filter(WorkspaceMember::user_id.eq(&user.id))
        .get()
        .await
        .unwrap();
    let [membership] = memberships.as_slice() else {
        panic!("Expected one personal workspace membership");
    };
    assert_eq!(membership.role, WorkspaceRole::Owner);
    let personal = Workspace::find(&membership.workspace_id).await.unwrap().unwrap();
    assert_eq!(personal.name, "Personal");
    let today = format!("/workspaces/{}/today", personal.id);
    let public = app.get("/home").with_cookies_from(&signed_in).await;
    public
        .assert_ok()
        .assert_dont_see(&user.name)
        .assert_dont_see(EMAIL)
        .assert_dont_see("todo-pairwise-subject");
    signed_in.assert_redirect_to(&today);
    app.get(&today).with_cookies_from(&signed_in).await.assert_ok();
    let cookie = signed_in
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find(|value| value.starts_with("__Host-"))
        .unwrap();
    let attributes = cookie.to_ascii_lowercase();
    assert!(attributes.contains("secure") && attributes.contains("httponly") && attributes.contains("samesite=lax"));
    assert!(!attributes.contains("domain="));
    assert_ne!(
        cookie.split(';').next(),
        start
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|item| item.to_str().ok())
            .find(|item| item.starts_with("__Host-"))
            .and_then(|item| item.split(';').next())
    );
    app.get(&callback).with_cookies_from(&start).await.assert_status(400);
    app.get("/workspaces")
        .with_cookies_from(&start)
        .await
        .assert_redirect_to("/auth/login");
    assert!(app.config().inertia.ssr);
    let workspace = app.get("/workspaces").with_cookies_from(&signed_in).await;
    workspace.assert_ok();
    assert!(!workspace.text().contains(">Workspaces</h1>"));
    app.get("/signed-out").await.assert_ok().assert_see("Signed out");

    app.post("/auth/logout")
        .with_cookies_from(&signed_in)
        .header("Sec-Fetch-Site", "cross-site")
        .await
        .assert_status(403)
        .assert_header("x-csrf-error", "token-mismatch");
    let logout = app.post("/auth/logout").with_cookies_from(&signed_in).await;
    logout.assert_redirect_to("/signed-out");
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_ok()
        .assert_dont_see(&user.name)
        .assert_dont_see(EMAIL)
        .assert_dont_see("todo-pairwise-subject");
    app.get("/workspaces")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/auth/login");
    app.get("/login").with_cookies_from(&logout).await.assert_not_found();

    for code in ["bad-nonce", "bad-signature", "collision"] {
        let start = app.get("/auth/login?return_to=//outside.example").await;
        let state = authorization(&start);
        app.get(format!("/auth/callback?code={code}&state={state}"))
            .with_cookies_from(&start)
            .await
            .assert_status(400);
    }
    let start = app.get("/auth/login").await;
    let state = authorization(&start);
    app.get(format!("/auth/callback?state={state}&error=access_denied"))
        .with_cookies_from(&start)
        .await
        .assert_status(400);
    app.get(format!("/auth/callback?state={state}&code=valid"))
        .with_cookies_from(&start)
        .await
        .assert_status(400);

    let start = app.get("/auth/login?return_to=//outside.example").await;
    let state = authorization(&start);
    let signed_in_at_home = app
        .get(format!("/auth/callback?state={state}&code=valid"))
        .with_cookies_from(&start)
        .await;
    signed_in_at_home.assert_redirect_to("/");
    app.get("/")
        .with_cookies_from(&signed_in_at_home)
        .await
        .assert_redirect_to(&today);
    assert_eq!(User::query().filter(User::email.eq(EMAIL)).count().await.unwrap(), 1);
    let guest = app.get(&today).await;
    guest.assert_redirect_to("/auth/login");
    let start = app.get("/auth/login").with_cookies_from(&guest).await;
    let state = authorization(&start);
    let signed_in = app
        .get(format!("/auth/callback?state={state}&code=valid"))
        .with_cookies_from(&start)
        .await;
    signed_in.assert_redirect_to(&today);
    let logout = app
        .post("/auth/logout")
        .with_cookies_from(&signed_in)
        .header("X-Inertia", "true")
        .await;
    logout.assert_status(409);
    assert_eq!(logout.headers()["x-inertia-location"], "/signed-out");
    assert_eq!(
        WorkspaceMember::query()
            .filter(WorkspaceMember::user_id.eq(&user.id))
            .count()
            .await
            .unwrap(),
        1
    );
}

#[laravel::test(app = application)]
async fn guest_document_checks_accounts_without_repeating_after_denial_or_logout(app: Application) {
    let start = app
        .get("/?source=reload")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "empty")
        .await;
    let state = authorization_with_prompt(&start, Some("none"));
    app.get("/auth/callback?error=login_required&state=wrong")
        .with_cookies_from(&start)
        .await
        .assert_status(400);
    let invalid = app
        .get("/?source=invalid")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "document")
        .await;
    let invalid_state = authorization_with_prompt(&invalid, Some("none"));
    app.get(format!(
        "/auth/callback?error=login_required&code=valid&state={invalid_state}"
    ))
    .with_cookies_from(&invalid)
    .await
    .assert_status(400);
    let denied = app
        .get(format!("/auth/callback?error=login_required&state={state}"))
        .with_cookies_from(&start)
        .await;
    denied.assert_redirect_to("/?source=reload");
    app.get(format!("/auth/callback?error=login_required&state={state}"))
        .with_cookies_from(&start)
        .await
        .assert_status(400);
    let guest = app
        .get("/?source=reload")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "document")
        .with_cookies_from(&denied)
        .await;
    guest.assert_ok();
    let reload = app
        .get("/?source=reload")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "document")
        .with_cookies_from(&guest)
        .await;
    let state = authorization_with_prompt(&reload, Some("none"));
    let signed_in = app
        .get(format!("/auth/callback?code=valid&state={state}"))
        .with_cookies_from(&reload)
        .await;
    signed_in.assert_redirect_to("/?source=reload");
    let logout = app.post("/auth/logout").with_cookies_from(&signed_in).await;
    app.get("/")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "document")
        .with_cookies_from(&logout)
        .await
        .assert_ok();
    let explicit = app.get("/auth/login").with_cookies_from(&logout).await;
    authorization(&explicit);
    app.get("/").header("X-Inertia", "true").await.assert_status(409);
    app.get("/")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "document")
        .header("Purpose", "prefetch")
        .await
        .assert_ok();
    app.get("/workspaces?from=deep-link")
        .header("Sec-Fetch-Mode", "navigate")
        .header("Sec-Fetch-Dest", "document")
        .await
        .assert_redirect_to("/auth/login");
}

fn authorization(response: &TestResponse) -> String {
    authorization_with_prompt(response, None)
}

fn authorization_with_prompt(response: &TestResponse, prompt: Option<&str>) -> String {
    response.assert_redirect();
    let url = Url::parse(response.headers()["location"].to_str().unwrap()).unwrap();
    assert_eq!(url.origin().ascii_serialization(), *ISSUER.get().unwrap());
    assert_eq!(url.path(), "/authorize");
    let params: HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(params["response_type"], "code");
    assert_eq!(params["client_id"], CLIENT_ID);
    assert_eq!(params["redirect_uri"], CALLBACK);
    assert_eq!(params["scope"], "openid profile email");
    assert_eq!(params["code_challenge_method"], "S256");
    assert_eq!(params.get("prompt").map(String::as_str), prompt);
    assert_ne!(params["state"], params["nonce"]);
    NONCES_BY_CHALLENGE
        .lock()
        .unwrap()
        .insert(params["code_challenge"].clone(), params["nonce"].clone());
    params["state"].clone()
}

fn serve(mut stream: TcpStream, issuer: &str) {
    let mut request = BufReader::new(&mut stream);
    let mut line = String::new();
    request.read_line(&mut line).unwrap();
    let path = line.split_ascii_whitespace().nth(1).unwrap().to_owned();
    let mut length = 0;
    let mut confidential = false;
    loop {
        line.clear();
        request.read_line(&mut line).unwrap();
        if line.trim().is_empty() {
            break;
        }
        let (name, value) = line.trim().split_once(':').unwrap();
        if name.eq_ignore_ascii_case("content-length") {
            length = value.trim().parse::<usize>().unwrap();
        }
        if name.eq_ignore_ascii_case("authorization") {
            confidential = value.trim() == "Basic dG9kby10ZXN0Om9pZGMtdGVzdA==";
        }
    }
    let mut body = vec![0; length];
    request.read_exact(&mut body).unwrap();
    let key = CoreRsaPrivateSigningKey::from_pem(
        include_str!("fixtures/oidc-test-key.pem"),
        Some(JsonWebKeyId::new("fixture".to_owned())),
    )
    .unwrap();
    let payload = match path.as_str() {
        "/.well-known/openid-configuration" => json!({
            "issuer": issuer,
            "authorization_endpoint": format!("{issuer}/authorize"),
            "token_endpoint": format!("{issuer}/token"),
            "jwks_uri": format!("{issuer}/jwks"),
            "response_types_supported": ["code"],
            "subject_types_supported": ["pairwise"],
            "id_token_signing_alg_values_supported": ["RS256"],
            "token_endpoint_auth_methods_supported": ["client_secret_basic"],
        }),
        "/jwks" => json!({ "keys": [key.as_verification_key()] }),
        "/token" => token(issuer, &body, confidential, &key),
        _ => panic!("Unexpected OIDC request path: {path}"),
    }
    .to_string();
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
        payload.len()
    )
    .unwrap();
}

fn token(issuer: &str, body: &[u8], confidential: bool, key: &CoreRsaPrivateSigningKey) -> serde_json::Value {
    let fields: HashMap<_, _> = form_urlencoded::parse(body).into_owned().collect();
    assert!(confidential);
    assert_eq!(fields["grant_type"], "authorization_code");
    assert_eq!(fields["redirect_uri"], CALLBACK);
    let verifier = PkceCodeVerifier::new(fields["code_verifier"].clone());
    let challenge = PkceCodeChallenge::from_code_verifier_sha256(&verifier);
    let nonce = NONCES_BY_CHALLENGE
        .lock()
        .unwrap()
        .get(challenge.as_str())
        .cloned()
        .unwrap();
    let subject = if fields["code"] == "collision" {
        "other-subject"
    } else {
        "todo-pairwise-subject"
    };
    let nonce = if fields["code"] == "bad-nonce" {
        "wrong".to_owned()
    } else {
        nonce
    };
    let now = SystemTime::now();
    let mut name = LocalizedClaim::new();
    name.insert(None, EndUserName::new(NAME.to_owned()));
    let signed = CoreIdToken::new(
        CoreIdTokenClaims::new(
            IssuerUrl::new(issuer.to_owned()).unwrap(),
            vec![Audience::new(CLIENT_ID.to_owned())],
            (now + Duration::from_secs(300)).into(),
            now.into(),
            StandardClaims::new(SubjectIdentifier::new(subject.to_owned()))
                .set_email(Some(EndUserEmail::new(EMAIL.to_owned())))
                .set_email_verified(Some(true))
                .set_name(Some(name)),
            EmptyAdditionalClaims {},
        )
        .set_nonce(Some(Nonce::new(nonce))),
        key,
        CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256,
        None,
        None,
    )
    .unwrap()
    .to_string();
    let signed = if fields["code"] == "bad-signature" {
        let (header, signature) = signed.rsplit_once('.').unwrap();
        let replacement = if signature.starts_with('A') { 'B' } else { 'A' };
        format!("{header}.{replacement}{}", &signature[1..])
    } else {
        signed
    };
    json!({ "access_token": "fake-access-token", "token_type": "Bearer", "id_token": signed })
}
