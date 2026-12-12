use std::sync::LazyLock;

use laravel::http::{NoContent, client};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::validation::invalid;
use reqwest::{Url, redirect, retry};
use serde_json::json;

use crate::config::services::Analytics;

static PROVIDERS: LazyLock<client::Client> = LazyLock::new(|| {
    client::Client::new()
        .configure_transport(|transport| transport.redirect(redirect::Policy::none()).retry(retry::never()))
});

#[laravel::input]
#[validate(anyone)]
#[serde(deny_unknown_fields)]
pub struct AnalyticsEvent {
    event: String,
    screen: Option<String>,
}

pub async fn store(session: Session, Valid(input): Valid<AnalyticsEvent>) -> laravel::Result<NoContent> {
    if !matches!(input.event.as_str(), "page_view" | "task_created" | "task_completed") {
        invalid!(event => "Select a supported event.");
    }
    if input.screen.as_deref().is_some_and(|screen| {
        !matches!(
            screen,
            "inbox"
                | "today"
                | "upcoming"
                | "completed"
                | "drafts"
                | "trash"
                | "project"
                | "label"
                | "filter"
                | "workspace"
                | "workspaces"
        )
    }) {
        invalid!(screen => "Select a supported screen.");
    }

    if (input.event == "page_view") != input.screen.is_some() {
        invalid!(screen => "Set the screen only for a page view.");
    }

    let app_config = laravel::config();
    let config = app_config.section::<Analytics>();
    let privacy_url = config.privacy_url.as_deref().and_then(|url| Url::parse(url).ok());
    if config.enabled.as_deref() != Some("true")
        || !privacy_url
            .is_some_and(|url| url.scheme() == "https" && url.username().is_empty() && url.password().is_none())
    {
        return Ok(NoContent);
    }

    if let (Some(measurement_id), Some(secret)) = (&config.ga_measurement_id, &config.ga_secret) {
        let client_id: String = session.get("analytics.client_id").unwrap_or_else(|| {
            let id = crate::models::new_id();
            session.put("analytics.client_id", &id);
            id
        });
        let params = match &input.screen {
            Some(screen) => json!({ "screen": screen }),
            None => json!({}),
        };
        let _ = PROVIDERS
            .post("https://www.google-analytics.com/mp/collect")
            .query([("measurement_id", measurement_id), ("api_secret", secret)])
            .timeout(2.seconds())
            .json(json!({
                "client_id": client_id,
                "consent": { "ad_user_data": "DENIED", "ad_personalization": "DENIED" },
                "events": [{ "name": input.event, "params": params }]
            }))
            .await;
    }

    if config.umami_script_url.as_deref() == Some("https://cloud.umami.is/script.js")
        && let Some(website) = &config.umami_website_id
    {
        let screen = input.screen.as_deref().unwrap_or("app");
        let mut payload = json!({
            "hostname": "todo",
            "url": format!("/{screen}"),
            "website": website,
        });
        if input.event != "page_view" {
            payload["name"] = json!(input.event);
        }
        let _ = PROVIDERS
            .post("https://gateway.umami.is/api/send")
            .header("User-Agent", "Todo/1.0")
            .timeout(2.seconds())
            .json(json!({ "type": "event", "payload": payload }))
            .await;
    }
    Ok(NoContent)
}
