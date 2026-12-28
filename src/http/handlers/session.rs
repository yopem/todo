use std::time::{Duration, Instant};

use laravel::auth::Auth;
use laravel::config::Section;
use laravel::head::{self, Head};
use laravel::http::{Method, Next, middleware};
use laravel::inertia::{self, Inertia, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::{Result, abort, cache, db};
use openidconnect::core::{
    CoreAuthPrompt, CoreClient, CoreJwsSigningAlgorithm, CoreProviderMetadata, CoreResponseType, CoreUserInfoClaims,
};
use openidconnect::{
    AuthenticationFlow, AuthorizationCode, ClaimsVerificationError, ClientId, ClientSecret, CsrfToken, IssuerUrl,
    Nonce, OAuth2TokenResponse, PkceCodeChallenge, PkceCodeVerifier, RedirectUrl, Scope, SignatureVerificationError,
    TokenResponse, reqwest, url::Url,
};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::config::services::{Accounts, auth_enabled};
use crate::http::oidc::{Callback, failure, private};
use crate::models::{User, Workspace, new_id};

const INTENDED: &str = "oidc_intended";
const PENDING: &str = "oidc_pending";
const GUEST_RETURN: &str = "oidc_guest_return";
const SIGNED_OUT: &str = "oidc_signed_out";
const LIFETIME: i64 = 300;
const DESTINATION: &str = "/";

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
    #[serde(default)]
    automatic: bool,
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
    if request.route_is(super::workspace::home) {
        let session = request.session()?;
        session.pull::<String>(INTENDED);
        if let Some(destination) = document_destination(&request)
            && !session.get::<bool>(SIGNED_OUT).unwrap_or(false)
        {
            if session.get::<String>(GUEST_RETURN).as_deref() == Some(destination) {
                session.forget(GUEST_RETURN);
            } else if !session.get::<Attempt>(PENDING).is_some_and(|attempt| {
                (0..LIFETIME).contains(&(laravel::now().timestamp().as_second() - attempt.issued_at))
            }) {
                let config = laravel::config();
                let accounts = config.section::<Accounts>();
                if let Some(url) = start(accounts, session, Some(destination)).await {
                    return Ok(private(Redirect::to(url).into_response()));
                }
            }
        }
        return Ok(landing_page("/auth/login"));
    }
    if request.method() == Method::GET
        && let Some(target) = request.uri().path_and_query()
        && let Some(path) = local_path(target.as_str())
    {
        request.session()?.put(INTENDED, path);
    }
    Ok(private(Redirect::to("/auth/login").into_response()))
}

pub async fn landing(request: Request) -> Result<Response> {
    if !auth_enabled() || !request.authenticated().await? {
        return Ok(private(Redirect::to("/").into_response()));
    }
    Ok(landing_page("/"))
}

fn landing_page(action_url: &str) -> Response {
    head::merge(Head::new().title("Make room for today."));
    let page = inertia::render("welcome", props! { "actionUrl" => action_url }).with_view_data("landing", true);
    private(page.into_response())
}

pub async fn create(
    config: Section<Accounts>,
    auth: Auth<User>,
    session: Session,
    inertia: Inertia,
) -> Result<Response> {
    enabled()?;
    if auth.check().await? {
        return Ok(Redirect::to(DESTINATION).into_response());
    }
    let Some(authorize) = start(&config, &session, None).await else {
        return Ok(failure(503));
    };
    session.forget(SIGNED_OUT);
    session.forget(GUEST_RETURN);
    Ok(private(inertia.location(&authorize).into_response()))
}

async fn start(config: &Accounts, session: &Session, automatic_destination: Option<&str>) -> Option<String> {
    let settings = settings(config)?;
    let http = http(&settings.issuer)?;
    let provider = discover(&settings.issuer, &http, false).await?;
    let client = CoreClient::from_provider_metadata(provider, settings.client_id, Some(settings.secret))
        .set_redirect_uri(settings.redirect_uri);
    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let authorize = client
        .authorize_url(
            AuthenticationFlow::<CoreResponseType>::AuthorizationCode,
            CsrfToken::new_random,
            Nonce::new_random,
        )
        .add_scope(Scope::new("profile".into()))
        .add_scope(Scope::new("email".into()))
        .set_pkce_challenge(challenge);
    let authorize = if automatic_destination.is_some() {
        authorize.add_prompt(CoreAuthPrompt::None)
    } else {
        authorize
    };
    let (authorize, state, nonce) = authorize.url();
    let destination = automatic_destination.map(str::to_owned).unwrap_or_else(|| {
        session
            .pull::<String>(INTENDED)
            .and_then(|path| local_path(&path).map(str::to_owned))
            .unwrap_or_else(|| DESTINATION.to_owned())
    });
    session.put(
        PENDING,
        Attempt {
            state,
            nonce,
            verifier,
            destination,
            replay_id: new_id(),
            issued_at: laravel::now().timestamp().as_second(),
            automatic: automatic_destination.is_some(),
        },
    );
    Some(authorize.to_string())
}

pub async fn store(
    config: Section<Accounts>,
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
    if !callback.matches_state(&attempt.state) || !(0..LIFETIME).contains(&age) {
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
    if attempt.automatic && callback.interaction_error().is_some_and(requires_interaction) {
        session.put(GUEST_RETURN, &attempt.destination);
        return Ok(private(Redirect::to(&attempt.destination).into_response()));
    }
    let Some(code) = callback.authorization_code() else {
        return Ok(failure(400));
    };
    let Some(settings) = settings(&config) else {
        return Ok(failure(503));
    };
    let destination = attempt.destination.clone();
    let automatic = attempt.automatic;
    let (user, personal) = match exchange(settings, attempt, code).await {
        Ok(Some(account)) => account,
        Ok(None) => return Ok(failure(400)),
        Err(_) => return Ok(failure(503)),
    };
    if auth.login(&user).await.is_err() {
        return Ok(failure(503));
    }
    session.forget(SIGNED_OUT);
    session.forget(GUEST_RETURN);
    let destination = match personal {
        Some(workspace) if !automatic => format!("/workspaces/{}/today", workspace.id),
        _ => local_path(&destination).unwrap_or(DESTINATION).to_owned(),
    };
    Ok(private(Redirect::to(destination).into_response()))
}

pub async fn destroy(auth: Auth<User>, session: Session, inertia: Inertia) -> Result<Response> {
    enabled()?;
    auth.logout().await?;
    session.put(SIGNED_OUT, true);
    inertia.clear_history();
    Ok(private(inertia.location("/signed-out").into_response()))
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

fn settings(config: &Accounts) -> Option<ClientSettings> {
    let mut missing = Vec::new();
    for (name, value) in [
        ("OIDC_ISSUER_URL", &config.issuer),
        ("OIDC_CLIENTS_CLIENT_ID", &config.client_id),
        ("OIDC_CLIENTS_CLIENT_SECRET", &config.client_secret),
        ("OIDC_REDIRECT_URI", &config.redirect_uri),
    ] {
        if value.as_deref().is_none_or(|value| value.trim().is_empty()) {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        tracing::warn!(?missing, "Missing Accounts settings");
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

fn document_destination(request: &Request) -> Option<&str> {
    // Chrome can send an empty destination when a service worker forwards navigation.
    if request.method() != Method::GET
        || request.header("sec-fetch-mode") != Some("navigate")
        || !matches!(request.header("sec-fetch-dest"), Some("document" | "empty"))
        || request.header("x-inertia").is_some()
        || request.header("sec-purpose").is_some()
        || request.header("purpose").is_some()
    {
        return None;
    }
    local_path(request.uri().path_and_query()?.as_str())
}

fn requires_interaction(error: &str) -> bool {
    matches!(
        error,
        "login_required" | "consent_required" | "interaction_required" | "account_selection_required"
    )
}

fn local_path(path: &str) -> Option<&str> {
    (path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && !path.bytes().any(|byte| byte.is_ascii_control()))
    .then_some(path)
}
