use app::models::{User, Workspace, WorkspaceMember, WorkspaceRole};
use laravel::testing::prelude::*;

fn enabled() -> Application {
    app::testing::configure()
        .with_envs([("AUTH_MODE", "true"), ("TINYAUTH_APPURL", "")])
        .create()
}

#[laravel::test(app = enabled)]
async fn enabled_mode_gates_pages_and_direct_requests(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::create_with_owner("Private", &owner.id).await?;
    let path = format!("/workspaces/{}", workspace.id);

    app.get(&path).await.assert_redirect_to("/auth/login");
    app.get(format!("{path}/calendar.ics"))
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post(format!("{path}/tasks"))
        .json(json!({"title": "Not authorized"}))
        .await
        .assert_unauthorized();
    app.get(&path).acting_as(&outsider).await.assert_not_found();
    app.get(&path).acting_as(&owner).await.assert_ok();
    app.post("/login")
        .json(json!({"email":owner.email,"password":"password"}))
        .await
        .assert_not_found();
    app.get("/auth/callback?code=untrusted&state=untrusted")
        .await
        .assert_status(400);
    app.get("/auth/login").await.assert_status(503);
    Ok(())
}

#[laravel::test]
async fn operator_can_create_an_account_without_passing_a_password_as_an_argument(app: Application) {
    app.command("user:create")
        .expects_question("Name", "Todo member")
        .expects_question("Email", "Member@todo.example")
        .expects_password("Password", "local-test-secret")
        .await
        .assert_successful()
        .assert_output_missing("local-test-secret")
        .assert_error_output_missing("local-test-secret");

    let user = User::first_where(User::email.eq("member@todo.example"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(user.name, "Todo member");
    let personal = Workspace::first_where(Workspace::name.eq("Personal"))
        .await
        .unwrap()
        .unwrap();
    let membership = WorkspaceMember::find_for(&personal.id, &user.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(membership.role, WorkspaceRole::Owner);
}

async fn use_workspace_anonymously(app: Application) {
    let list = app.get("/workspaces").await;
    list.assert_ok();
    let created = app.post("/workspaces").form([("name", "Open workspace")]).await;
    created.assert_redirect();
    let location = created.headers()["location"].to_str().unwrap();
    app.get(location).await.assert_ok();
    app.post(format!("{location}/tasks"))
        .form([("title", "Open task")])
        .await
        .assert_redirect_to(location);
    app.get(format!("{location}/calendar.ics")).await.assert_ok();
    app.get("/auth/login").await.assert_not_found();
    app.get("/auth/callback").await.assert_not_found();
    app.post("/auth/logout").await.assert_not_found();
}

#[test]
fn unsupported_modes_stop_startup_without_exposing_the_value() {
    for value in ["TRUE", "yes", "1", " true ", "invalid-secret-value"] {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_todo"))
            .env("AUTH_MODE", value)
            .arg("list")
            .output()
            .unwrap();
        assert!(!output.status.success());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("AUTH_MODE"));
        if value == "invalid-secret-value" {
            assert!(!stderr.contains(value));
            assert!(!String::from_utf8_lossy(&output.stdout).contains(value));
        }
    }
}

#[laravel::test]
fn supported_modes_and_framework_blank_aliases_keep_their_meaning() {
    use app::config::services::YopemAccounts;
    use laravel::config::Env;

    for (value, enabled) in [
        ("true", true),
        ("false", false),
        ("off", false),
        ("", false),
        ("null", false),
        ("empty", false),
        ("(null)", false),
        ("(empty)", false),
        ("NULL", false),
    ] {
        let env = Env::from_iter([("AUTH_MODE", value)]);
        assert_eq!(YopemAccounts::from_env(&env).enabled(), enabled);
        app::testing::configure().with_env("AUTH_MODE", value).create();
    }
    assert!(!YopemAccounts::from_env(&Env::default()).enabled());
}

#[laravel::test(app = app::testing::create)]
async fn missing_mode_is_anonymous(app: Application) {
    use_workspace_anonymously(app).await;
}

#[laravel::test]
fn only_oidc_sessions_override_unsafe_cookie_settings() {
    use laravel::config::session::Driver;
    use laravel_core::cookie::same_site::SameSite;

    for mode in ["true", "off", "false"] {
        let app = app::testing::configure()
            .with_envs([
                ("AUTH_MODE", mode),
                ("SESSION_DRIVER", "cookie"),
                ("SESSION_COOKIE", "custom"),
                ("SESSION_DOMAIN", "example.test"),
                ("SESSION_PATH", "/custom"),
                ("SESSION_SECURE_COOKIE", "false"),
                ("SESSION_HTTP_ONLY", "false"),
                ("SESSION_SAME_SITE", "strict"),
            ])
            .create();
        let session = &app.config().session;
        if mode == "true" {
            assert_eq!(session.driver, Driver::Database);
            assert_eq!(session.cookie, "__Host-custom_oidc");
            assert_eq!(session.path, "/");
            assert!(session.domain.is_none());
            assert_eq!(session.secure, Some(true));
            assert!(session.http_only);
            assert_eq!(session.same_site, SameSite::Lax);
        } else {
            assert_eq!(session.driver, Driver::Cookie);
            assert_eq!(session.cookie, "custom");
            assert_eq!(session.path, "/custom");
            assert_eq!(session.domain.as_deref(), Some("example.test"));
            assert_eq!(session.secure, Some(false));
            assert!(!session.http_only);
            assert_eq!(session.same_site, SameSite::Strict);
        }
    }
}
