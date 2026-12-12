use std::num::NonZeroU16;

use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::Throttle;
use laravel::{Application, inertia, model};

use crate::http::handlers::readiness;
use crate::http::middleware::{HandleInertiaRequests, browser_security_headers};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, env| {
            config.inertia.ssr = true;
            if let Some(port) = env.get::<NonZeroU16>("APP_PORT") {
                config.server.port = port.get();
            }
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .routes(|route| {
                    route.get("/ready", readiness::show);
                    route.view("/offline.html", "offline");
                })
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .append(browser_security_headers)
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests));
                })
                .api(|api| {
                    api.append(Throttle::per_minute(60).bucket("public-api"));
                });
        })
}

pub fn create() -> Application {
    configure().create()
}
