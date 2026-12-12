//! Design 01, rows E1 and E2: the only two requests answered.

use sss_core::request::{Bad, ChannelKey, Request, page_answer, read, refusal, upgrade_answer};
use sss_core::tuning::{HEAD_MAX, REQUEST_LINE_MAX};

const HOST: &str = "192.168.20.180:8443";
const KEY: &str = "dGhlIHNhbXBsZSBub25jZQ==";

fn page(extra: &str) -> Vec<u8> {
    format!("GET / HTTP/1.1\r\nHost: {HOST}\r\n{extra}\r\n").into_bytes()
}

/// A channel request with one header line replaced or removed.
fn channel(swap: &str, with: &str) -> Vec<u8> {
    let lines = [
        format!("Host: {HOST}\r\n"),
        "Upgrade: websocket\r\n".to_owned(),
        "Connection: keep-alive, Upgrade\r\n".to_owned(),
        "Sec-WebSocket-Version: 13\r\n".to_owned(),
        format!("Origin: https://{HOST}\r\n"),
        format!("Sec-WebSocket-Key: {KEY}\r\n"),
    ];
    let lines: String = lines
        .iter()
        .map(|l| {
            if l.starts_with(swap) {
                with
            } else {
                l.as_str()
            }
        })
        .collect();
    format!("GET /channel HTTP/1.1\r\n{lines}\r\n").into_bytes()
}

// Row E1.
// BREAK: the page request is refused, or taken for the channel.
#[test]
fn the_page_is_asked_for_plainly() {
    assert_eq!(read(&page(""), HOST), Ok(Request::Page));
    assert_eq!(
        read(&page("User-Agent: Safari\r\nAccept: */*\r\n"), HOST),
        Ok(Request::Page)
    );
}

// Row E1.
// BREAK: the key handed on is not the key that was sent.
#[test]
fn the_channel_is_asked_for_with_its_key() {
    let key = ChannelKey::new(KEY).unwrap();
    assert_eq!(read(&channel("-", ""), HOST), Ok(Request::Channel(key)));
}

// Row E1: nothing else is answered.
// BREAK: any other method, path or version is served.
#[test]
fn any_other_request_line_is_refused() {
    let with_line = |line: &str| format!("{line}\r\nHost: {HOST}\r\n\r\n").into_bytes();
    assert_eq!(read(&with_line("POST / HTTP/1.1"), HOST), Err(Bad::Method));
    assert_eq!(read(&with_line("get / HTTP/1.1"), HOST), Err(Bad::Method));
    assert_eq!(
        read(&with_line("GET /index.html HTTP/1.1"), HOST),
        Err(Bad::Target)
    );
    assert_eq!(
        read(&with_line("GET /channel?x=1 HTTP/1.1"), HOST),
        Err(Bad::Target)
    );
    assert_eq!(
        read(&with_line("GET /../etc/passwd HTTP/1.1"), HOST),
        Err(Bad::Target)
    );
    assert_eq!(read(&with_line("GET / HTTP/1.0"), HOST), Err(Bad::Version));
    assert_eq!(
        read(&with_line("GET  / HTTP/1.1"), HOST),
        Err(Bad::RequestLine)
    );
    assert_eq!(read(&with_line("GET /"), HOST), Err(Bad::RequestLine));
    assert_eq!(read(&with_line(""), HOST), Err(Bad::RequestLine));
}

// Row E2: the limits. A head of HEAD_MAX bytes is read; one byte more is not.
// BREAK: the head limit is off by one, or not checked.
#[test]
fn a_head_over_its_limit_is_refused() {
    let padded = |total: usize| {
        let fixed = page("X-Pad: \r\n").len();
        page(&format!("X-Pad: {}\r\n", "a".repeat(total - fixed)))
    };
    assert_eq!(padded(HEAD_MAX).len(), HEAD_MAX);
    assert_eq!(read(&padded(HEAD_MAX), HOST), Ok(Request::Page));
    assert_eq!(read(&padded(HEAD_MAX + 1), HOST), Err(Bad::TooLong));
}

// Row E2: the request line has its own, shorter limit.
// BREAK: the request-line limit is not checked.
#[test]
fn a_request_line_over_its_limit_is_refused() {
    let long = format!("GET /{} HTTP/1.1", "a".repeat(REQUEST_LINE_MAX));
    let head = format!("{long}\r\nHost: {HOST}\r\n\r\n").into_bytes();
    assert!(head.len() <= HEAD_MAX);
    assert_eq!(read(&head, HOST), Err(Bad::TooLong));
}

// Row E2: malformed in any way.
// BREAK: one of the strictness checks is removed (each line has its own break).
#[test]
fn a_malformed_head_is_refused() {
    assert_eq!(read(&page("X: a\0b\r\n"), HOST), Err(Bad::NotPlainText));
    assert_eq!(read(&page("X: a\tb\r\n"), HOST), Err(Bad::NotPlainText));
    assert_eq!(
        read(&page("X: caf\u{e9}\r\n"), HOST),
        Err(Bad::NotPlainText)
    );
    assert_eq!(read(&page("X: a\rb\r\n"), HOST), Err(Bad::NotPlainText));
    assert_eq!(read(&page("X: a\nb\r\n"), HOST), Err(Bad::NotPlainText));
    assert_eq!(read(&page("no colon here\r\n"), HOST), Err(Bad::Header));
    assert_eq!(read(&page(": empty name\r\n"), HOST), Err(Bad::Header));
    assert_eq!(read(&page("Bad Name: x\r\n"), HOST), Err(Bad::Header));
    let unix_endings = format!("GET / HTTP/1.1\nHost: {HOST}\n\n");
    assert!(read(unix_endings.as_bytes(), HOST).is_err());
    let unfinished = format!("GET / HTTP/1.1\r\nHost: {HOST}\r\n");
    assert_eq!(read(unfinished.as_bytes(), HOST), Err(Bad::Header));
}

// Row E2: two readings of one request are how requests get smuggled.
// BREAK: a repeated header is accepted and one of the two is used.
#[test]
fn a_repeated_header_or_a_body_is_refused() {
    assert_eq!(
        read(&page(&format!("host: {HOST}\r\n")), HOST),
        Err(Bad::Repeated)
    );
    assert_eq!(
        read(&page("Content-Length: 5\r\n"), HOST),
        Err(Bad::HasBody)
    );
    assert_eq!(
        read(&page("Transfer-Encoding: chunked\r\n"), HOST),
        Err(Bad::HasBody)
    );
}

// Law L1, row A4: a page on some other site, or a name that merely points
// at this computer, must not be able to talk to it.
// BREAK: the host check is dropped.
#[test]
fn a_request_for_any_other_host_is_refused() {
    let other = b"GET / HTTP/1.1\r\nHost: evil.example:8443\r\n\r\n";
    assert_eq!(read(other, HOST), Err(Bad::Host));
    assert_eq!(read(b"GET / HTTP/1.1\r\n\r\n", HOST), Err(Bad::Host));
    assert_eq!(
        read(&channel("Host", "Host: 192.168.20.180\r\n"), HOST),
        Err(Bad::Host)
    );
}

// Law L1: only this program's own page may open the channel.
// BREAK: the origin check is dropped.
#[test]
fn the_channel_is_refused_to_any_other_page() {
    let from = |origin: &str| channel("Origin", origin);
    assert_eq!(
        read(&from("Origin: https://evil.example\r\n"), HOST),
        Err(Bad::Origin)
    );
    assert_eq!(
        read(&from(&format!("Origin: http://{HOST}\r\n")), HOST),
        Err(Bad::Origin)
    );
    assert_eq!(read(&from("Origin: null\r\n"), HOST), Err(Bad::Origin));
    assert_eq!(read(&from(""), HOST), Err(Bad::Origin));
}

// Row E1: the channel request must be a real upgrade with a real key.
// BREAK: a missing upgrade header or a malformed key is let through.
#[test]
fn a_channel_request_that_is_not_a_proper_upgrade_is_refused() {
    assert_eq!(read(&channel("Upgrade", ""), HOST), Err(Bad::NotAnUpgrade));
    assert_eq!(
        read(&channel("Upgrade", "Upgrade: h2c\r\n"), HOST),
        Err(Bad::NotAnUpgrade)
    );
    assert_eq!(
        read(&channel("Connection", ""), HOST),
        Err(Bad::NotAnUpgrade)
    );
    assert_eq!(
        read(
            &channel("Sec-WebSocket-Version", "Sec-WebSocket-Version: 8\r\n"),
            HOST
        ),
        Err(Bad::NotAnUpgrade)
    );
    for key in [
        "",
        "short==",
        "dGhlIHNhbXBsZSBub25jZQ=",
        "dGhlIHNhbXBsZSBub25j!!==",
        "é",
    ] {
        let line = format!("Sec-WebSocket-Key: {key}\r\n");
        let got = read(&channel("Sec-WebSocket-Key", &line), HOST);
        assert!(
            matches!(got, Err(Bad::Key | Bad::NotPlainText)),
            "{key:?} gave {got:?}"
        );
    }
    assert_eq!(read(&channel("Sec-WebSocket-Key", ""), HOST), Err(Bad::Key));
}

// "How it is put together": the page's answer tells the browser to run
// only this page's script and to talk only to this program.
// BREAK: the script's fingerprint or the connect address is left out.
#[test]
fn the_page_answer_carries_the_page_and_its_limits() {
    let answer = String::from_utf8(page_answer("<p>h\u{e9}</p>", "HASH=", HOST)).unwrap();
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"));
    assert_eq!(body, "<p>h\u{e9}</p>");
    assert!(head.contains("Content-Length: 10\r\n"), "{head}");
    assert!(head.contains("script-src 'sha256-HASH='"));
    assert!(head.contains("default-src 'none'"));
    assert!(head.contains(&format!("connect-src wss://{HOST}")));
    assert!(head.contains("frame-ancestors 'none'"));
}

// BREAK: a refusal or the upgrade answer has the wrong status line.
#[test]
fn the_other_answers_say_what_they_are() {
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap();
    assert!(text(refusal(Bad::Target)).starts_with("HTTP/1.1 404 "));
    assert!(text(refusal(Bad::Method)).starts_with("HTTP/1.1 405 "));
    assert!(text(refusal(Bad::Host)).starts_with("HTTP/1.1 400 "));
    assert!(text(refusal(Bad::Host)).ends_with("Connection: close\r\n\r\n"));
    let upgrade = text(upgrade_answer("ACCEPT="));
    assert!(upgrade.starts_with("HTTP/1.1 101 "));
    assert!(upgrade.contains("Sec-WebSocket-Accept: ACCEPT=\r\n"));
    assert!(upgrade.ends_with("\r\n\r\n"));
}
