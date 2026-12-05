use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{calendar_feed, labels, projects, sections, sitemap, tasks, workspace};

pub fn routes(route: &mut Router) {
    route.get("/", workspace::index);
    route.get("/calendar.ics", calendar_feed::show);
    route.get("/about", sitemap::about);
    route.get("/sitemap.xml", sitemap::show);
    route.get("/robots.txt", sitemap::robots);

    route.post("/projects", projects::store);
    route.patch("/projects/{id}", projects::update);
    route.delete("/projects/{id}", projects::destroy);

    route.post("/sections", sections::store);
    route.patch("/sections/{id}", sections::update);
    route.delete("/sections/{id}", sections::destroy);

    route.post("/tasks", tasks::store);
    route.patch("/tasks/{id}", tasks::update);
    route.delete("/tasks/{id}", tasks::destroy);

    route.post("/labels", labels::store);
    route.patch("/labels/{id}", labels::update);
    route.delete("/labels/{id}", labels::destroy);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
