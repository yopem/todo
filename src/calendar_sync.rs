use std::collections::HashSet;
use std::net::IpAddr;
use std::time::Duration;

use percent_encoding::percent_decode_str;
use reqwest::header::{ACCEPT_ENCODING, CONTENT_TYPE, ETAG, IF_MATCH, IF_NONE_MATCH};
use reqwest::{Client, Method, RequestBuilder, Response, StatusCode, Url};
use roxmltree::{Document, Node, ParsingOptions};

const DAV: &str = "DAV:";
const CALDAV: &str = "urn:ietf:params:xml:ns:caldav";
const MAX_METADATA: usize = 8 * 1024;
const MAX_CALENDAR: usize = 1024 * 1024;
const MAX_INVENTORY: usize = 8 * 1024 * 1024;
const PROPFIND_BODY: &str = r#"<d:propfind xmlns:d="DAV:"><d:prop><d:resourcetype/><d:getetag/></d:prop></d:propfind>"#;

#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[error("invalid calendar URL or credentials")]
    InvalidConfig,
    #[error("DAV href is outside the configured calendar or has an invalid path")]
    UnsafeHref,
    #[error("invalid strong ETag")]
    InvalidEtag,
    /// HTTP 412, or a GET that returns a different strong ETag.
    #[error("the calendar resource changed or a precondition failed")]
    Conflict,
    #[error("unexpected calendar HTTP status {0}")]
    Status(u16),
    #[error("calendar HTTP request failed")]
    Http(#[source] reqwest::Error),
    #[error("calendar payload exceeds the size limit")]
    TooLarge,
    #[error("invalid calendar response: {0}")]
    Protocol(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrongEtag(String);

impl StrongEtag {
    pub fn parse(value: &str) -> Result<Self, TransportError> {
        let opaque = value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .ok_or(TransportError::InvalidEtag)?;
        if value.len() > MAX_METADATA || !opaque.bytes().all(|byte| matches!(byte, 0x21 | 0x23..=0x7e)) {
            return Err(TransportError::InvalidEtag);
        }
        Ok(Self(value.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct CalendarResource {
    pub href: String,
    pub etag: StrongEtag,
}

pub struct CalendarTransport {
    client: Client,
    collection: Url,
    username: String,
    password: String,
}

impl CalendarTransport {
    pub fn new(calendar_url: &str, username: &str, password: &str) -> Result<Self, TransportError> {
        let collection = parse_url(calendar_url).ok_or(TransportError::InvalidConfig)?;
        if username.is_empty()
            || username.contains(':')
            || password.is_empty()
            || username.len().saturating_add(password.len()) > MAX_METADATA
            || username.chars().chain(password.chars()).any(char::is_control)
        {
            return Err(TransportError::InvalidConfig);
        }
        laravel_core::tls::install_crypto_provider();
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .no_proxy()
            .no_gzip()
            .no_brotli()
            .no_deflate()
            .no_zstd()
            .timeout(Duration::from_secs(15))
            .build()
            .map_err(http_error)?;
        Ok(Self {
            client,
            collection,
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }

    /// Return all direct members, or an error if a reported member cannot be read.
    pub async fn inventory(&self) -> Result<Vec<CalendarResource>, TransportError> {
        let response = self
            .request(
                Method::from_bytes(b"PROPFIND").expect("valid DAV method"),
                self.collection.clone(),
            )
            .header("depth", "1")
            .header(CONTENT_TYPE, "application/xml; charset=utf-8")
            .body(PROPFIND_BODY)
            .send()
            .await
            .map_err(http_error)?;
        if response.status() != StatusCode::MULTI_STATUS {
            return Err(TransportError::Status(response.status().as_u16()));
        }
        let xml = read_body(response, MAX_INVENTORY).await?;
        self.parse_inventory(&xml)
    }

    pub async fn get(&self, href: &str, etag: &StrongEtag) -> Result<String, TransportError> {
        let request = self
            .request(Method::GET, self.member_url(href)?)
            .header(IF_MATCH, etag.as_str());
        let response = send_conditional(request, &[StatusCode::OK]).await?;
        let mut tags = response.headers().get_all(ETAG).iter();
        let tag = tags
            .next()
            .and_then(|value| value.to_str().ok())
            .and_then(|value| StrongEtag::parse(value).ok())
            .filter(|_| tags.next().is_none())
            .ok_or(TransportError::Protocol("GET did not return one strong ETag"))?;
        if &tag != etag {
            return Err(TransportError::Conflict);
        }
        read_body(response, MAX_CALENDAR).await
    }

    pub async fn create(&self, href: &str, ical: &str) -> Result<(), TransportError> {
        let request = self.put(href, ical)?.header(IF_NONE_MATCH, "*");
        send_conditional(request, &[StatusCode::CREATED]).await?;
        Ok(())
    }

    pub async fn update(&self, href: &str, etag: &StrongEtag, ical: &str) -> Result<(), TransportError> {
        let request = self.put(href, ical)?.header(IF_MATCH, etag.as_str());
        send_conditional(request, &[StatusCode::OK, StatusCode::NO_CONTENT]).await?;
        Ok(())
    }

    pub async fn delete(&self, href: &str, etag: &StrongEtag) -> Result<(), TransportError> {
        let request = self
            .request(Method::DELETE, self.member_url(href)?)
            .header(IF_MATCH, etag.as_str());
        send_conditional(request, &[StatusCode::OK, StatusCode::NO_CONTENT]).await?;
        Ok(())
    }

    fn put(&self, href: &str, ical: &str) -> Result<RequestBuilder, TransportError> {
        if ical.len() > MAX_CALENDAR {
            return Err(TransportError::TooLarge);
        }
        Ok(self
            .request(Method::PUT, self.member_url(href)?)
            .header(CONTENT_TYPE, "text/calendar; charset=utf-8")
            .body(ical.to_owned()))
    }

    fn request(&self, method: Method, url: Url) -> RequestBuilder {
        self.client
            .request(method, url)
            .basic_auth(&self.username, Some(&self.password))
            .header(ACCEPT_ENCODING, "identity")
    }

    fn member_url(&self, href: &str) -> Result<Url, TransportError> {
        let url = self.resolve_href(href)?;
        if !self.is_direct_member(url.path()) {
            return Err(TransportError::UnsafeHref);
        }
        Ok(url)
    }

    fn resolve_href(&self, href: &str) -> Result<Url, TransportError> {
        let url = if href.starts_with('/') {
            if !valid_path(href) {
                return Err(TransportError::UnsafeHref);
            }
            self.collection.join(href).ok().filter(|url| url.path() == href)
        } else {
            parse_url(href)
        };
        url.filter(|url| url.origin() == self.collection.origin())
            .ok_or(TransportError::UnsafeHref)
    }

    fn is_direct_member(&self, path: &str) -> bool {
        path.strip_prefix(self.collection.path().trim_end_matches('/'))
            .and_then(|suffix| suffix.strip_prefix('/'))
            .is_some_and(|name| !name.is_empty() && !name.contains('/'))
    }

    fn parse_inventory(&self, xml: &str) -> Result<Vec<CalendarResource>, TransportError> {
        let document = Document::parse_with_options(
            xml,
            ParsingOptions {
                nodes_limit: 250_000,
                ..ParsingOptions::default()
            },
        )
        .map_err(|_| TransportError::Protocol("malformed or oversized DAV XML"))?;
        let root = document.root_element();
        if !root.has_tag_name((DAV, "multistatus")) {
            return Err(TransportError::Protocol("expected DAV multistatus"));
        }

        let mut saw_collection = false;
        let mut seen = HashSet::new();
        let mut resources = Vec::new();
        for response in children(root, "response") {
            let href = text(required_child(response, "href")?)?;
            let url = self.resolve_href(href.trim())?;
            if let Some(status) = one_child(response, "status")? {
                require_ok(status)?;
            }
            let path = url.path();
            if !seen.insert(percent_decode_str(path.trim_end_matches('/')).collect::<Vec<_>>()) {
                return Err(TransportError::Protocol("duplicate DAV href"));
            }
            let is_self = path.trim_end_matches('/') == self.collection.path().trim_end_matches('/');
            if !is_self && !self.is_direct_member(path) {
                return Err(TransportError::UnsafeHref);
            }

            let resource_type = property(response, "resourcetype")?;
            let is_collection = children(resource_type, "collection").next().is_some();
            if is_self {
                if !is_collection
                    || !resource_type
                        .children()
                        .any(|node| node.has_tag_name((CALDAV, "calendar")))
                {
                    return Err(TransportError::Protocol("configured resource is not a CalDAV calendar"));
                }
                saw_collection = true;
                continue;
            }
            if is_collection {
                return Err(TransportError::Protocol("calendar contains a nested collection"));
            }
            let tag = text(property(response, "getetag")?)?;
            let etag =
                StrongEtag::parse(tag.trim()).map_err(|_| TransportError::Protocol("DAV member has no strong ETag"))?;
            resources.push(CalendarResource {
                href: path.to_owned(),
                etag,
            });
        }
        if !saw_collection {
            return Err(TransportError::Protocol("inventory omits the calendar itself"));
        }
        Ok(resources)
    }
}

fn parse_url(value: &str) -> Option<Url> {
    let (scheme, rest) = value.split_once("://")?;
    let (authority, _) = rest.split_once('/')?;
    let path = &rest[authority.len()..];
    if value.len() > MAX_METADATA
        || authority.is_empty()
        || authority.contains(['@', '\\', '?', '#', '%'])
        || !authority.bytes().all(|byte| byte.is_ascii_graphic())
        || !valid_path(path)
    {
        return None;
    }
    match scheme {
        "https" => (),
        "http" => {
            let literal = if let Some(ipv6) = authority.strip_prefix('[') {
                ipv6.split_once(']')?.0
            } else {
                authority.split(':').next()?
            };
            if !literal.parse::<IpAddr>().ok()?.is_loopback() {
                return None;
            }
        }
        _ => return None,
    }
    Url::parse(value).ok().filter(|url| url.path() == path)
}

fn valid_path(path: &str) -> bool {
    let Some(segments) = path.strip_prefix('/') else {
        return false;
    };
    if path.len() > MAX_METADATA || path.starts_with("//") {
        return false;
    }
    let segments = segments.strip_suffix('/').unwrap_or(segments);
    segments.is_empty()
        || segments.split('/').all(|segment| {
            if segment.is_empty()
                || !segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-._~!$&'()*+,=:@%".contains(&byte))
            {
                return false;
            }
            let decoded: Vec<_> = percent_decode_str(segment).collect();
            // A second decode or a path separator must not change the target.
            decoded != b"."
                && decoded != b".."
                && !decoded
                    .iter()
                    .any(|byte| byte.is_ascii_control() || b"%/\\?#;".contains(byte))
        })
}

async fn send_conditional(request: RequestBuilder, expected: &[StatusCode]) -> Result<Response, TransportError> {
    let response = request.send().await.map_err(http_error)?;
    match response.status() {
        status if expected.contains(&status) => Ok(response),
        StatusCode::PRECONDITION_FAILED => Err(TransportError::Conflict),
        status => Err(TransportError::Status(status.as_u16())),
    }
}

fn http_error(error: reqwest::Error) -> TransportError {
    TransportError::Http(error.without_url())
}

async fn read_body(mut response: Response, limit: usize) -> Result<String, TransportError> {
    if response.content_length().is_some_and(|length| length > limit as u64) {
        return Err(TransportError::TooLarge);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(http_error)? {
        if chunk.len() > limit - body.len() {
            return Err(TransportError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    String::from_utf8(body).map_err(|_| TransportError::Protocol("body is not UTF-8"))
}

fn children<'a, 'input>(node: Node<'a, 'input>, name: &'static str) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| child.has_tag_name((DAV, name)))
}

fn one_child<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'static str,
) -> Result<Option<Node<'a, 'input>>, TransportError> {
    let mut matches = children(node, name);
    let first = matches.next();
    if matches.next().is_some() {
        return Err(TransportError::Protocol("duplicate DAV element"));
    }
    Ok(first)
}

fn required_child<'a, 'input>(node: Node<'a, 'input>, name: &'static str) -> Result<Node<'a, 'input>, TransportError> {
    one_child(node, name)?.ok_or(TransportError::Protocol("missing DAV element"))
}

fn text(node: Node<'_, '_>) -> Result<String, TransportError> {
    let mut value = String::new();
    for child in node.children() {
        if child.is_element() {
            return Err(TransportError::Protocol("unexpected DAV element in text"));
        }
        if let Some(text) = child.text().filter(|_| child.is_text()) {
            value.push_str(text);
        }
    }
    Ok(value)
}

fn require_ok(status: Node<'_, '_>) -> Result<(), TransportError> {
    let value = text(status)?;
    let mut parts = value.split_ascii_whitespace();
    let (_, code) = parts
        .next()
        .filter(|version| version.starts_with("HTTP/"))
        .zip(
            parts
                .next()
                .and_then(|code| StatusCode::from_bytes(code.as_bytes()).ok()),
        )
        .ok_or(TransportError::Protocol("invalid DAV status"))?;
    if code != StatusCode::OK {
        return Err(TransportError::Status(code.as_u16()));
    }
    Ok(())
}

fn property<'a, 'input>(response: Node<'a, 'input>, name: &'static str) -> Result<Node<'a, 'input>, TransportError> {
    let mut found = None;
    for propstat in children(response, "propstat") {
        let prop = required_child(propstat, "prop")?;
        let status = required_child(propstat, "status")?;
        if let Some(value) = one_child(prop, name)? {
            require_ok(status)?;
            if found.replace(value).is_some() {
                return Err(TransportError::Protocol("duplicate DAV property"));
            }
        }
    }
    found.ok_or(TransportError::Protocol("missing required DAV property"))
}
