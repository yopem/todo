use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;

use crate::http::handlers::{
    calendar_feed, labels, projects, resource_trash, robots, sections, session, task_comments, tasks, workspace,
    workspace_members,
};

pub fn routes(route: &mut Router) {
    route
        .get("/auth/login", session::create)
        .middleware(Throttle::per_minute(15).bucket("oidc-start"));
    route
        .get("/auth/callback", session::store)
        .middleware(Throttle::per_minute(30).bucket("oidc-callback"));
    route.post("/auth/logout", session::destroy);
    route.view("/signed-out", "signed-out");
    route.get("/robots.txt", robots::show);

    route.middleware(session::require_account).group(|route| {
        route.get("/", workspace::home);
        route.get("/workspaces", workspace::index);
        route.post("/workspaces", workspace::store);
        route
            .prefix("/workspaces/{workspace_id}")
            .middleware(workspace::require_member)
            .group(|route| {
                route.get("/", workspace::show);
                for path in VIEWS {
                    route.get(path, workspace::show);
                }
                route.get("/calendar.ics", calendar_feed::show);
                route.post("/members", workspace_members::store);
                route.delete("/members/{user_id}", workspace_members::destroy);

                route.post("/projects", projects::store);
                route.patch("/projects/{id}", projects::update);
                route.delete("/projects/{id}", projects::destroy);

                route.post("/sections", sections::store);
                route.patch("/sections/{id}", sections::update);
                route.delete("/sections/{id}", sections::destroy);

                route.post("/tasks", tasks::store);
                route.patch("/tasks/{id}", tasks::update);
                route.delete("/tasks/{id}", tasks::destroy);
                route.get("/tasks/{task_id}/comments", task_comments::index);
                route.post("/tasks/{task_id}/comments", task_comments::store);
                route.patch("/tasks/{task_id}/comments/{id}", task_comments::update);
                route.delete("/tasks/{task_id}/comments/{id}", task_comments::destroy);

                route.post("/labels", labels::store);
                route.patch("/labels/{id}", labels::update);
                route.delete("/labels/{id}", labels::destroy);
                route.delete("/{resource}/{id}/trash", resource_trash::destroy);
                route.delete("/{resource}/{id}/permanent", resource_trash::purge);
            });
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}

const VIEWS: [&str; 11] = [
    "/inbox",
    "/today",
    "/upcoming",
    "/completed",
    "/drafts",
    "/trash",
    "/projects/{id}",
    "/labels/{id}",
    "/filters/priority",
    "/filters/no-date",
    "/filters/saved/{id}",
];
