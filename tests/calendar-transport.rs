use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

use app::calendar_sync::{CalendarTransport, StrongEtag, TransportError};

const CALENDAR: &str = "/owner/todo";
const ITEM: &str = "/owner/todo/task.ics";
const AUTH: &str = "authorization: Basic b3duZXI6Zml4dHVyZQ==";
const VCALENDAR: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Todo//Transport Test//EN\r\nBEGIN:VTODO\r\nUID:transport-test\r\nDTSTAMP:20260101T000000Z\r\nSUMMARY:First\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";

#[tokio::test]
async fn inventory_get_and_writes_use_exact_urls_and_preconditions() {
    let listener = listen();
    let url = url(&listener);
    let absolute_item = format!("{url}/task%20copy.ics");
    let server = thread::spawn(move || {
        let (stream, request, _) = receive(&listener);
        assert_request(&request, "PROPFIND", CALENDAR, "depth: 1");
        send(
            stream,
            "207 Multi-Status",
            "",
            &inventory(&format!(
                "{}{}",
                entry(ITEM, "&quot;one&quot;"),
                entry(&absolute_item, "&quot;two&quot;")
            )),
        );
        let (stream, request, _) = receive(&listener);
        assert_request(&request, "GET", ITEM, "if-match: \"one\"");
        send(stream, "200 OK", "ETag: \"one\"\r\n", VCALENDAR);
        let (stream, request, body) = receive(&listener);
        assert_request(&request, "PUT", ITEM, "if-none-match: *");
        assert!(request.contains("content-type: text/calendar; charset=utf-8\r\n"));
        assert_eq!(body, VCALENDAR.as_bytes());
        send(stream, "201 Created", "", "");
        let (stream, request, _) = receive(&listener);
        assert_request(&request, "PUT", ITEM, "if-match: \"one\"");
        send(stream, "204 No Content", "", "");
        let (stream, request, _) = receive(&listener);
        assert_request(&request, "DELETE", ITEM, "if-match: \"one\"");
        send(stream, "204 No Content", "", "");
    });

    let calendar = client(&url);
    let items = calendar.inventory().await.unwrap();
    assert_eq!(items.len(), 2);
    let item = items.iter().find(|item| item.href == ITEM).unwrap();
    assert_eq!(item.etag.as_str(), "\"one\"");
    assert!(items.iter().any(|item| item.href == "/owner/todo/task%20copy.ics"));
    assert_eq!(calendar.get(&item.href, &item.etag).await.unwrap(), VCALENDAR);
    calendar.create(ITEM, VCALENDAR).await.unwrap();
    calendar.update(ITEM, &item.etag, VCALENDAR).await.unwrap();
    calendar.delete(ITEM, &item.etag).await.unwrap();
    server.join().unwrap();
}

#[tokio::test]
async fn redirect_conflict_and_other_http_failures_remain_distinct() {
    let listener = listen();
    let url = url(&listener);
    let server = thread::spawn(move || {
        let (stream, request, _) = receive(&listener);
        assert_request(&request, "PROPFIND", CALENDAR, "depth: 1");
        send(stream, "302 Found", "Location: /other/calendar\r\n", "");
        let (stream, request, _) = receive(&listener);
        assert_request(&request, "DELETE", ITEM, "if-match: \"one\"");
        send(stream, "412 Precondition Failed", "", "");
        for status in ["404 Not Found", "409 Conflict", "507 Insufficient Storage"] {
            let (stream, request, _) = receive(&listener);
            assert_request(&request, "GET", ITEM, "if-match: \"one\"");
            send(stream, status, "", "private response");
        }
        let (stream, _, _) = receive(&listener);
        send(stream, "200 OK", "ETag: \"two\"\r\n", VCALENDAR);
    });

    let calendar = client(&url);
    let tag = StrongEtag::parse("\"one\"").unwrap();
    assert!(matches!(calendar.inventory().await, Err(TransportError::Status(302))));
    assert!(matches!(
        calendar.delete(ITEM, &tag).await,
        Err(TransportError::Conflict)
    ));
    for expected in [404, 409, 507] {
        let error = calendar.get(ITEM, &tag).await.unwrap_err();
        assert!(matches!(error, TransportError::Status(actual) if actual == expected));
        assert!(!error.to_string().contains("private response"));
    }
    assert!(matches!(calendar.get(ITEM, &tag).await, Err(TransportError::Conflict)));
    server.join().unwrap();
}

#[tokio::test]
async fn inventory_never_returns_a_partial_or_ambiguous_listing() {
    let good = entry(ITEM, "&quot;one&quot;");
    let cases = [
        (inventory(""), None),
        (
            format!("<d:multistatus xmlns:d=\"DAV:\">{good}</d:multistatus>"),
            Some(0),
        ),
        (inventory(&format!("{good}{good}")), Some(0)),
        (
            inventory(&format!("{good}{}", entry("/owner/todo/%74ask.ics", "&quot;two&quot;"))),
            Some(0),
        ),
        (inventory(&entry(ITEM, "W/&quot;one&quot;")), Some(0)),
        (inventory(&good.replace("d:getetag", "fake:getetag")), Some(0)),
        (
            inventory(&good.replace("HTTP/1.1 200 OK", "HTTP/1.1 403 Forbidden")),
            Some(403),
        ),
        (
            inventory(&format!(
                "{good}<d:response><d:href>{ITEM}</d:href><d:status>HTTP/1.1 507 Insufficient Storage</d:status></d:response>"
            )),
            Some(507),
        ),
        (
            inventory(&entry(
                "https://elsewhere.invalid/owner/todo/task.ics",
                "&quot;one&quot;",
            )),
            Some(0),
        ),
        (
            inventory(&entry("/owner/todo/nested/task.ics", "&quot;one&quot;")),
            Some(0),
        ),
        (
            inventory(&good.replace("<d:resourcetype/>", "<d:resourcetype><d:collection/></d:resourcetype>")),
            Some(0),
        ),
        (inventory(&good).replace("</d:multistatus>", ""), Some(0)),
        (format!("<!DOCTYPE d:multistatus []>{}", inventory(&good)), Some(0)),
    ];
    let expected = cases.each_ref().map(|(_, status)| *status);
    let listener = listen();
    let calendar = client(&url(&listener));
    let server = thread::spawn(move || {
        for (xml, _) in cases {
            let (stream, _, _) = receive(&listener);
            send(stream, "207 Multi-Status", "", &xml);
        }
    });
    for expected in expected {
        let result = calendar.inventory().await;
        match expected {
            None => assert!(result.unwrap().is_empty()),
            Some(0) => assert!(
                matches!(
                    result,
                    Err(TransportError::Protocol(_)) | Err(TransportError::UnsafeHref)
                ),
                "{result:?}"
            ),
            Some(status) => assert!(
                matches!(result, Err(TransportError::Status(actual)) if actual == status),
                "{result:?}"
            ),
        }
    }
    server.join().unwrap();
}

#[tokio::test]
async fn unsafe_destinations_tags_and_oversize_writes_send_nothing() {
    let listener = listen();
    listener.set_nonblocking(true).unwrap();
    let url = url(&listener);
    for invalid in [
        "http://example.com/owner/todo",
        "ftp://127.0.0.1/owner/todo",
        "http://user:pass@127.0.0.1/owner/todo",
        "http://127.0.0.1/owner/%2e%2e/todo",
        "http://127.0.0.1/owner/todo?query",
        "http://127.1/owner/todo",
    ] {
        assert!(
            CalendarTransport::new(invalid, "owner", "fixture").is_err(),
            "{invalid}"
        );
    }
    let calendar = client(&url);
    let tag = StrongEtag::parse("\"one\"").unwrap();
    for bad_tag in ["W/\"weak\"", "*", "\"one\", \"two\"", "\"new\nline\"", "one"] {
        assert!(StrongEtag::parse(bad_tag).is_err());
    }
    for bad in [
        CALENDAR,
        "//elsewhere.invalid/owner/todo/task.ics",
        "https://elsewhere.invalid/owner/todo/task.ics",
        "/owner/todo-sibling/task.ics",
        "/owner/todo/../task.ics",
        "/owner/todo/%2e%2e/task.ics",
        "/owner/todo/x%2ftask.ics",
        "/owner/todo/x%5ctask.ics",
        "/owner/todo/x%252ftask.ics",
        "/owner/todo/x%zz.ics",
        "/owner/todo/task.ics?query",
        "/owner/todo/task.ics#fragment",
    ] {
        assert!(
            matches!(calendar.delete(bad, &tag).await, Err(TransportError::UnsafeHref)),
            "{bad}"
        );
    }
    assert!(matches!(
        calendar.create(ITEM, &"x".repeat(1024 * 1024 + 1)).await,
        Err(TransportError::TooLarge)
    ));
    assert_eq!(listener.accept().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
}

#[tokio::test]
async fn response_limit_applies_to_streamed_bodies_without_content_length() {
    let listener = listen();
    let calendar = client(&url(&listener));
    let server = thread::spawn(move || {
        let (mut stream, _, _) = receive(&listener);
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nETag: \"one\"\r\nConnection: close\r\n\r\n")
            .unwrap();
        let _ = stream.write_all(&vec![b'x'; 1024 * 1024 + 1]);
    });
    let tag = StrongEtag::parse("\"one\"").unwrap();
    assert!(matches!(calendar.get(ITEM, &tag).await, Err(TransportError::TooLarge)));
    server.join().unwrap();
}

#[tokio::test]
async fn total_timeout_covers_the_response_body() {
    let listener = listen();
    let calendar = client(&url(&listener));
    let (stop, wait) = std::sync::mpsc::channel();
    let server = thread::spawn(move || {
        let (mut stream, _, _) = receive(&listener);
        stream
            .write_all(b"HTTP/1.1 200 OK\r\nETag: \"one\"\r\nContent-Length: 100\r\n\r\nx")
            .unwrap();
        let _ = wait.recv_timeout(Duration::from_secs(25));
    });
    let start = Instant::now();
    let result = calendar.get(ITEM, &StrongEtag::parse("\"one\"").unwrap()).await;
    stop.send(()).unwrap();
    server.join().unwrap();
    assert!(matches!(result, Err(TransportError::Http(ref error)) if error.is_timeout()));
    assert!(start.elapsed() < Duration::from_secs(25));
}

#[tokio::test]
#[ignore = "requires a fresh disposable Radicale calendar; see docs/calendar-transport.md"]
async fn radicale_round_trip() {
    let url = std::env::var("TODO_TEST_RADICALE_URL").unwrap();
    assert!(url.starts_with("http://127.0.0.1:"));
    assert!(url.ends_with("/owner/transport-test/"));
    let calendar = client(&url);
    let href = "/owner/transport-test/task.ics";
    assert!(calendar.inventory().await.unwrap().is_empty());
    calendar.create(href, VCALENDAR).await.unwrap();
    assert!(matches!(
        calendar.create(href, VCALENDAR).await,
        Err(TransportError::Conflict)
    ));
    let items = calendar.inventory().await.unwrap();
    let [first] = items.as_slice() else {
        panic!("expected exactly one item")
    };
    assert_eq!(first.href, href);
    assert!(calendar.get(href, &first.etag).await.unwrap().contains("SUMMARY:First"));
    let changed = VCALENDAR.replace("SUMMARY:First", "SUMMARY:Second");
    calendar.update(href, &first.etag, &changed).await.unwrap();
    assert!(matches!(
        calendar.update(href, &first.etag, VCALENDAR).await,
        Err(TransportError::Conflict)
    ));
    assert!(matches!(
        calendar.delete(href, &first.etag).await,
        Err(TransportError::Conflict)
    ));
    let items = calendar.inventory().await.unwrap();
    let [second] = items.as_slice() else {
        panic!("expected exactly one item")
    };
    assert_ne!(first.etag, second.etag);
    assert!(
        calendar
            .get(href, &second.etag)
            .await
            .unwrap()
            .contains("SUMMARY:Second")
    );
    calendar.delete(href, &second.etag).await.unwrap();
    assert!(calendar.inventory().await.unwrap().is_empty());
    assert!(matches!(
        calendar.get(href, &second.etag).await,
        Err(TransportError::Status(404))
    ));
}

fn listen() -> TcpListener {
    TcpListener::bind("127.0.0.1:0").unwrap()
}

fn url(listener: &TcpListener) -> String {
    format!("http://{}{CALENDAR}", listener.local_addr().unwrap())
}

fn client(url: &str) -> CalendarTransport {
    CalendarTransport::new(url, "owner", "fixture").unwrap()
}

fn entry(href: &str, tag: &str) -> String {
    format!(
        "<d:response><d:href>{href}</d:href><d:propstat><d:prop><d:resourcetype/><d:getetag>{tag}</d:getetag></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>"
    )
}

fn inventory(entries: &str) -> String {
    format!(
        "<d:multistatus xmlns:d=\"DAV:\" xmlns:c=\"urn:ietf:params:xml:ns:caldav\" xmlns:fake=\"not:DAV\"><d:response><d:href>{CALENDAR}/</d:href><d:propstat><d:prop><d:resourcetype><d:collection/><c:calendar/></d:resourcetype></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response>{entries}</d:multistatus>"
    )
}

fn receive(listener: &TcpListener) -> (TcpStream, String, Vec<u8>) {
    let (stream, _) = listener.accept().unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut reader = BufReader::new(stream);
    let mut headers = String::new();
    assert_ne!(reader.read_line(&mut headers).unwrap(), 0);
    loop {
        let mut line = String::new();
        assert_ne!(reader.read_line(&mut line).unwrap(), 0);
        if line == "\r\n" {
            break;
        }
        headers.push_str(&line);
    }
    let size = headers
        .lines()
        .find_map(|line| line.strip_prefix("content-length: "))
        .map_or(0, |size| size.parse().unwrap());
    let mut body = vec![0; size];
    reader.read_exact(&mut body).unwrap();
    (reader.into_inner(), headers, body)
}

fn assert_request(request: &str, method: &str, path: &str, header: &str) {
    assert!(
        request.starts_with(&format!("{method} {path} HTTP/1.1\r\n")),
        "{request}"
    );
    assert!(request.contains(&format!("{AUTH}\r\n")), "{request}");
    assert!(request.contains(&format!("{header}\r\n")), "{request}");
}

fn send(mut stream: TcpStream, status: &str, headers: &str, body: &str) {
    write!(
        stream,
        "HTTP/1.1 {status}\r\n{headers}Connection: close\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    )
    .unwrap();
}
