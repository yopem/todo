use std::time::{Duration, Instant};

use laravel::auth::Auth;
use laravel::config::Section;
use laravel::http::{Method, Next, middleware};
use laravel::inertia::Inertia;
use laravel::model::create;
use laravel::prelude::*;
use laravel::{Result, abort, cache, db};
use openidconnect::core::{
    CoreClient, CoreJwsSigningAlgorithm, CoreProviderMetadata, CoreResponseType, CoreUserInfoClaims,
};
use openidconnect::{
    AuthenticationFlow, AuthorizationCode, ClaimsVerificationError, ClientId, ClientSecret, CsrfToken, IssuerUrl,
    Nonce, OAuth2TokenResponse, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, SignatureVerificationError,
    TokenResponse, reqwest, url::Url,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::config::services::{YopemAccounts, auth_enabled};
use crate::models::{User, Workspace, new_id};

const INTENDED: &str = "oidc_intended";
const PENDING: &str = "oidc_pending";
const LIFETIME: i64 = 300;
const DESTINATION: &str = "/workspaces";

static DISCOVERY: Mutex<Option<(Instant, CoreProviderMetadata)>> = Mutex::const_new(None);

struct ClientSettings {
    issuer: IssuerUrl,
    client_id: ClientId,
    secret: ClientSecret,
    redirect_uri: RedirectUrl,
}

#[derive(Serialize, Deserialize)]
struct Attempt {
    state: CsrfToken,
    nonce: Nonce,
    verifier: PkceCodeVerifier,
    destination: String,
    replay_id: String,
    issued_at: i64,
}

#[laravel::query]
struct Callback {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

#[middleware]
pub async fn require_account(request: Request, next: Next) -> Result<Response> {
    if !auth_enabled() {
        return Ok(next.run(request).await);
    }
    if request.authenticated().await? {
        return Ok(next
            .run(request)
            .await
            .with_header("cache-control", "private, no-store")
            .into_response());
    }
    if request.expects_json() || request.route_is(super::calendar_feed::show) {
        return Err(abort(401));
    }
    if request.method() == Method::GET
        && let Some(target) = request.uri().path_and_query()
        && let Some(path) = local_path(target.as_str())
    {
        request.session()?.put(INTENDED, path);
    }
    Ok(private(Redirect::to("/auth/login").into_response()))
}

pub async fn create(
    config: Section<YopemAccounts>,
    auth: Auth<User>,
    session: Session,
    inertia: Inertia,
) -> Result<Response> {
    enabled()?;
    if auth.check().await? {
        return Ok(Redirect::to(DESTINATION).into_response());
    }
    let Some(settings) = settings(&config) else {
        return Ok(failure(503));
    };
    let Some(http) = http(&settings.issuer) else {
        return Ok(failure(503));
    };
    let Some(provider) = discover(&settings.issuer, &http, false).await else {
        return Ok(failure(503));
    };
    let client = CoreClient::from_provider_metadata(provider, settings.client_id, Some(settings.secret))
        .set_redirect_uri(settings.redirect_uri);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (authorize, state, nonce) = client
        .authorize_url(
            AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("profile".into()))
        .add_scope(Scope::new("email".into()))
        .set_pkce_challenge(challenge)
        .url();
    let destination = session
        .pull::<String>(INTENDED)
        .and_then(|path| local_path(&path).map(str::to_owned))
        .unwrap_or_else(|| DESTINATION.to_owned());
    session.put(
        PENDING,
        Attempt {
            state,
            nonce,
            verifier,
            destination,
            replay_id: new_id(),
            issued_at: laravel::now().timestamp().as_second(),
        },
    );
    Ok(private(inertia.location(authorize.as_str()).into_response()))
}

pub async fn store(
    config: Section<YopemAccounts>,
    auth: Auth<User>,
    session: Session,
    request: Request,
) -> Result<Response> {
    enabled()?;
    let Ok(callback) = request.query::<Callback>().await else {
        return Ok(failure(400));
    };
    let Some(attempt) = session.get::<Attempt>(PENDING) else {
        return Ok(failure(400));
    };
    let age = laravel::now().timestamp().as_second() - attempt.issued_at;
    if callback.state.map(CsrfToken::new).as_ref() != Some(&attempt.state) || !(0..LIFETIME).contains(&age) {
        return Ok(failure(400));
    }
    session.forget(PENDING);
    // A session can be read by two callback requests before either response writes it back.
    let replay_key = format!("oidc-used:{}", attempt.replay_id);
    let Ok(replay_store) = cache::store("database") else {
        return Ok(failure(503));
    };
    match replay_store.add(&replay_key, true, 5.minutes()).await {
        Ok(true) => {}
        Ok(false) => return Ok(failure(400)),
        Err(_) => return Ok(failure(503)),
    }
    let Some(code) = callback
        .code
        .filter(|code| callback.error.is_none() && !code.is_empty())
    else {
        return Ok(failure(400));
    };
    let Some(settings) = settings(&config) else {
        return Ok(failure(503));
    };
    let destination = attempt.destination.clone();
    let (user, personal) = match exchange(settings, attempt, code).await {
        Ok(Some(account)) => account,
        Ok(None) => return Ok(failure(400)),
        Err(_) => return Ok(failure(503)),
    };
    if auth.login(&user).await.is_err() {
        return Ok(failure(503));
    }
    let destination = match personal {
        Some(workspace) => format!("/workspaces/{}/today", workspace.id),
        None => local_path(&destination).unwrap_or(DESTINATION).to_owned(),
    };
    Ok(private(Redirect::to(destination).into_response()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> Result<Response> {
    enabled()?;
    auth.logout().await?;
    inertia.clear_history();
    Ok(private(inertia.location("/about").into_response()))
}

async fn exchange(
    settings: ClientSettings,
    attempt: Attempt,
    code: String,
) -> Result<Option<(User, Option<Workspace>)>> {
    let Some(http) = http(&settings.issuer) else {
        return Ok(None);
    };
    let Some(provider) = discover(&settings.issuer, &http, false).await else {
        return Ok(None);
    };
    let client = CoreClient::from_provider_metadata(provider, settings.client_id.clone(), Some(settings.secret))
        .set_redirect_uri(settings.redirect_uri);
    let Ok(exchange) = client.exchange_code(AuthorizationCode::new(code)) else {
        return Ok(None);
    };
    let Ok(tokens) = exchange.set_pkce_verifier(attempt.verifier).request_async(&http).await else {
        return Ok(None);
    };
    let Some(token) = tokens.id_token() else {
        return Ok(None);
    };
    let verifier = client
        .id_token_verifier()
        .set_allowed_algs([CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256]);
    let claims = match token.claims(&verifier, &attempt.nonce) {
        Ok(claims) => claims,
        Err(ClaimsVerificationError::SignatureVerification(SignatureVerificationError::NoMatchingKey)) => {
            let Some(provider) = discover(&settings.issuer, &http, true).await else {
                return Ok(None);
            };
            let refreshed = CoreClient::from_provider_metadata(provider, settings.client_id, None);
            let verifier = refreshed
                .id_token_verifier()
                .set_allowed_algs([CoreJwsSigningAlgorithm::RsaSsaPkcs1V15Sha256]);
            let Ok(claims) = token.claims(&verifier, &attempt.nonce) else {
                return Ok(None);
            };
            claims
        }
        Err(_) => return Ok(None),
    };
    let subject = claims.subject();
    if subject.is_empty() || subject.len() > 255 || !subject.is_ascii() {
        return Ok(None);
    }
    if let Some(user) = account(&settings.issuer, subject).await? {
        return Ok(Some((user, None)));
    }
    let (email, name) = if claims.email_verified() == Some(true)
        && let Some(email) = claims.email()
    {
        (
            email.to_string(),
            claims
                .name()
                .and_then(|name| name.get(None))
                .map(|name| name.as_str().to_owned()),
        )
    } else {
        let Ok(request) = client.user_info(tokens.access_token().clone(), Some(subject.clone())) else {
            return Ok(None);
        };
        let Ok::<CoreUserInfoClaims, _>(info) = request.request_async(&http).await else {
            return Ok(None);
        };
        let Some(email) = info.email().filter(|_| info.email_verified() == Some(true)) else {
            return Ok(None);
        };
        (
            email.to_string(),
            info.name()
                .and_then(|name| name.get(None))
                .map(|name| name.as_str().to_owned()),
        )
    };
    let email = email.trim().to_lowercase();
    if email.len() > 255 || !email.contains('@') {
        return Ok(None);
    }
    let name = name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty() && name.chars().count() <= 255)
        .unwrap_or(&email);
    enroll(&settings.issuer, subject, &email, name).await
}

async fn account(issuer: &str, subject: &str) -> Result<Option<User>> {
    let id: Option<String> = db::table("oidc_identities")
        .filter(db::col("issuer").eq(issuer) & db::col("subject").eq(subject))
        .value("user_id")
        .await?;
    match id {
        Some(id) => User::find(id).await,
        None => Ok(None),
    }
}

async fn enroll(issuer: &str, subject: &str, email: &str, name: &str) -> Result<Option<(User, Option<Workspace>)>> {
    db::transaction(async |tx| {
        tx.query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
            .bind(format!("oidc:{issuer}:{subject}"))
            .statement()
            .await?;
        if let Some(user) = account(issuer, subject).await? {
            return Ok(Some((user, None)));
        }
        if User::first_where(User::email.eq(email)).await?.is_some() {
            return Ok(None);
        }
        let user = create!(User {
            id: new_id(),
            name: name,
            email: email,
            email_verified_at: laravel::now(),
            password: Nonce::new_random().secret().as_str(),
        })
        .await?;
        db::table("oidc_identities")
            .insert(db::values! {
                issuer: issuer,
                subject: subject,
                user_id: &user.id,
            })
            .await?;
        let workspace = Workspace::create_with_owner("Personal", &user.id).await?;
        Ok(Some((user, Some(workspace))))
    })
    .await
}

async fn discover(issuer: &IssuerUrl, http: &reqwest::Client, refresh: bool) -> Option<CoreProviderMetadata> {
    let mut cached = DISCOVERY.lock().await;
    if !refresh
        && let Some((at, provider)) = &*cached
        && at.elapsed() < Duration::from_secs(300)
        && provider.issuer() == issuer
    {
        return Some(provider.clone());
    }
    let provider = CoreProviderMetadata::discover_async(issuer.clone(), http).await.ok()?;
    let origin = issuer.url().origin();
    if provider.issuer() != issuer
        || provider.authorization_endpoint().url().origin() != origin
        || provider.token_endpoint()?.url().origin() != origin
        || provider.jwks_uri().url().origin() != origin
        || provider
            .userinfo_endpoint()
            .is_some_and(|value| value.url().origin() != origin)
    {
        return None;
    }
    *cached = Some((Instant::now(), provider.clone()));
    Some(provider)
}

fn settings(config: &YopemAccounts) -> Option<ClientSettings> {
    let mut missing = Vec::new();
    for (name, value) in [
        ("TINYAUTH_APPURL", &config.issuer),
        ("TINYAUTH_OIDC_CLIENTS_TODO_CLIENTID", &config.client_id),
        ("TINYAUTH_OIDC_CLIENTS_TODO_CLIENTSECRET", &config.client_secret),
        ("TINYAUTH_OIDC_REDIRECTURI", &config.redirect_uri),
    ] {
        if value.as_deref().is_none_or(|value| value.trim().is_empty()) {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        tracing::warn!(?missing, "Missing Yopem Accounts settings");
        return None;
    }
    let issuer = IssuerUrl::new(config.issuer.clone()?).ok()?;
    let redirect_uri = RedirectUrl::new(config.redirect_uri.clone()?).ok()?;
    if !trusted_url(issuer.url()) || !trusted_url(redirect_uri.url()) || redirect_uri.url().path() != "/auth/callback" {
        return None;
    }
    Some(ClientSettings {
        issuer,
        client_id: ClientId::new(config.client_id.clone()?),
        secret: ClientSecret::new(config.client_secret.clone()?),
        redirect_uri,
    })
}

fn trusted_url(url: &Url) -> bool {
    (url.scheme() == "https" || is_loopback(url))
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && url.host().is_some()
}

fn is_loopback(url: &Url) -> bool {
    url.scheme() == "http" && matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"))
}

fn http(issuer: &IssuerUrl) -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .https_only(!is_loopback(issuer.url()))
        .timeout(Duration::from_secs(10))
        .build()
        .ok()
}

fn enabled() -> Result<()> {
    if !auth_enabled() {
        return Err(abort(404));
    }
    Ok(())
}

fn local_path(path: &str) -> Option<&str> {
    (path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.bytes().any(|byte| byte.is_ascii_control()))
    .then_some(path)
}

fn failure(status: u16) -> Response {
    let mut response = laravel::view::Html::raw(
        "<p>Could not sign in with Yopem Accounts.</p><p><a href=\"/auth/login\">Try again</a></p>",
    )
    .into_response();
    *response.status_mut() = laravel::http::StatusCode::from_u16(status).expect("valid OIDC error status");
    private(response)
}

fn private(mut response: Response) -> Response {
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("valid cache directive"));
    response
        .headers_mut()
        .insert("referrer-policy", "no-referrer".parse().expect("valid referrer policy"));
    response
}
