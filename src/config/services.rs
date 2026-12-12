use laravel::config::session::{Driver, Session};
use laravel::config::{Env, Section};
use laravel_core::cookie::same_site::SameSite;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Analytics {
    #[env("PUBLIC_ANALYTICS_ENABLED")]
    pub enabled: Option<String>,
    #[env("PUBLIC_ANALYTICS_PRIVACY_URL")]
    pub privacy_url: Option<String>,
    #[env("PUBLIC_GA_MEASUREMENT_ID")]
    pub ga_measurement_id: Option<String>,
    #[env("GA_MEASUREMENT_PROTOCOL_SECRET")]
    pub ga_secret: Option<String>,
    #[env("PUBLIC_UMAMI_SCRIPT_URL")]
    pub umami_script_url: Option<String>,
    #[env("PUBLIC_UMAMI_WEBSITE_ID")]
    pub umami_website_id: Option<String>,
}

#[derive(Clone, Section)]
pub struct YopemAccounts {
    #[env("AUTH_MODE")]
    mode: Option<String>,
    #[env("TINYAUTH_APPURL")]
    pub issuer: Option<String>,
    #[env("TINYAUTH_OIDC_CLIENTS_TODO_CLIENTID")]
    pub client_id: Option<String>,
    #[env("TINYAUTH_OIDC_CLIENTS_TODO_CLIENTSECRET")]
    pub client_secret: Option<String>,
    #[env("TINYAUTH_OIDC_REDIRECTURI")]
    pub redirect_uri: Option<String>,
}

impl YopemAccounts {
    pub fn enabled(&self) -> bool {
        self.mode.as_deref() == Some("true")
    }
}

pub fn auth_enabled() -> bool {
    laravel::config().section::<YopemAccounts>().enabled()
}

#[laravel::config::section]
fn session(env: &Env) -> Session {
    let mut session = Session::from_env(env);
    let accounts = YopemAccounts::from_env(env);
    // shortcut: Laravel treats blank aliases as unset; reject them when it can distinguish them.
    assert!(
        matches!(accounts.mode.as_deref(), None | Some("true" | "false" | "off")),
        "AUTH_MODE must be true, false, or off"
    );
    if accounts.enabled() {
        // Keep sessions from the old password sign-in out of the OIDC guard.
        session.cookie = format!("__Host-{}_oidc", session.cookie);
        session.path = "/".into();
        session.domain = None;
        session.secure = Some(true);
        session.http_only = true;
        session.same_site = SameSite::Lax;
        if session.driver == Driver::Cookie {
            session.driver = Driver::Database;
        }
    }
    session
}
