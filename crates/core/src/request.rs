//! The only two requests answered, read strictly (rows E1, E2).
//! Everything here is pure.

use crate::phrase::Phrase;
use crate::tuning::{HEAD_MAX, REQUEST_LINE_MAX};

/// A request this program answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Page,
    Channel(ChannelKey),
}

/// The key a browser sends when it asks to open the message channel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelKey(String);

impl ChannelKey {
    /// Refuses anything that is not 16 bytes written in base64.
    pub fn new(text: &str) -> Option<ChannelKey> {
        let (body, tail) = text.split_at_checked(22)?;
        let in_alphabet = |c: char| c.is_ascii_alphanumeric() || c == '+' || c == '/';
        (tail == "==" && body.chars().all(in_alphabet)).then(|| ChannelKey(text.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Why a request is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bad {
    TooLong,
    NotPlainText,
    RequestLine,
    Method,
    Target,
    Version,
    Header,
    Repeated,
    HasBody,
    Host,
    Origin,
    NotAnUpgrade,
    Key,
    /// The whole head did not arrive in time.
    TooSlow,
    /// Nothing readable arrived: broken HTTPS, or closed before a request.
    Unreadable,
    /// A request in plain HTTP, sent to this HTTPS-only door.
    NotHttps,
    /// In open mode: the request did not carry the passphrase.
    NoPhrase,
}

enum Target {
    Page,
    Channel,
}

/// Reads a whole request head, up to and including its blank line. `host`
/// is this program's own address and port: a request that names any other
/// host, or a channel request from any other page, is refused. In open
/// mode there is a `phrase`, and it is looked for before anything else of
/// the request is read (design 05, row O3).
pub fn read(head: &[u8], host: &str, phrase: Option<&Phrase>) -> Result<Request, Bad> {
    match phrase {
        Some(phrase) => read_plain(&phrase.taken_from(head).ok_or(Bad::NoPhrase)?, host),
        None => read_plain(head, host),
    }
}

fn read_plain(head: &[u8], host: &str) -> Result<Request, Bad> {
    if head.len() > HEAD_MAX {
        return Err(Bad::TooLong);
    }
    if !head.iter().all(|b| matches!(b, 0x20..=0x7E | b'\r' | b'\n')) {
        return Err(Bad::NotPlainText);
    }
    let text = std::str::from_utf8(head).map_err(|_| Bad::NotPlainText)?;
    let text = text.strip_suffix("\r\n\r\n").ok_or(Bad::Header)?;
    let mut lines = text.split("\r\n");
    let target = target_of(lines.next().unwrap_or(""))?;
    let headers = headers_of(lines)?;
    if find(&headers, "host") != Some(host) {
        return Err(Bad::Host);
    }
    match target {
        Target::Page => Ok(Request::Page),
        Target::Channel => channel_of(&headers, host),
    }
}

fn target_of(line: &str) -> Result<Target, Bad> {
    if line.len() > REQUEST_LINE_MAX {
        return Err(Bad::TooLong);
    }
    if line.contains(['\r', '\n']) {
        return Err(Bad::NotPlainText);
    }
    let parts: Vec<&str> = line.split(' ').collect();
    let &[method, target, version] = parts.as_slice() else {
        return Err(Bad::RequestLine);
    };
    if method != "GET" {
        return Err(Bad::Method);
    }
    if version != "HTTP/1.1" {
        return Err(Bad::Version);
    }
    match target {
        "/" => Ok(Target::Page),
        "/channel" => Ok(Target::Channel),
        _ => Err(Bad::Target),
    }
}

type Headers = Vec<(String, String)>;

fn headers_of<'a>(lines: impl Iterator<Item = &'a str>) -> Result<Headers, Bad> {
    let mut headers = Headers::new();
    for line in lines {
        if line.contains(['\r', '\n']) {
            return Err(Bad::NotPlainText);
        }
        let (name, value) = line.split_once(':').ok_or(Bad::Header)?;
        let is_name = |c: char| c.is_ascii_alphanumeric() || c == '-';
        if name.is_empty() || !name.chars().all(is_name) {
            return Err(Bad::Header);
        }
        let name = name.to_ascii_lowercase();
        if name == "content-length" || name == "transfer-encoding" {
            return Err(Bad::HasBody);
        }
        if find(&headers, &name).is_some() {
            return Err(Bad::Repeated);
        }
        headers.push((name, value.trim_matches(' ').to_owned()));
    }
    Ok(headers)
}

fn find<'a>(headers: &'a Headers, name: &str) -> Option<&'a str> {
    headers.iter().find(|(n, _)| n == name).map(|(_, v)| v.as_str())
}

fn channel_of(headers: &Headers, host: &str) -> Result<Request, Bad> {
    let get = |name| find(headers, name).unwrap_or("");
    let asks_upgrade =
        get("connection").split(',').any(|t| t.trim().eq_ignore_ascii_case("upgrade"));
    let to_channel = get("upgrade").eq_ignore_ascii_case("websocket");
    if !asks_upgrade || !to_channel || get("sec-websocket-version") != "13" {
        return Err(Bad::NotAnUpgrade);
    }
    if get("origin") != format!("https://{host}") {
        return Err(Bad::Origin);
    }
    ChannelKey::new(get("sec-websocket-key")).map(Request::Channel).ok_or(Bad::Key)
}

/// The answer that carries the page. `script_hash` is the base64 SHA-256 of
/// the page's script, so the browser runs that script and no other.
pub fn page_answer(html: &str, script_hash: &str, host: &str) -> Vec<u8> {
    let policy = format!(
        "default-src 'none'; script-src 'sha256-{script_hash}'; style-src 'unsafe-inline'; \
         img-src blob:; connect-src wss://{host}; base-uri 'none'; form-action 'none'; \
         frame-ancestors 'none'"
    );
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\n\
         Content-Length: {}\r\nContent-Security-Policy: {policy}\r\n\
         X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{html}",
        html.len()
    )
    .into_bytes()
}

/// The answer to a request whose head could not even be read whole: too
/// long, too slow, not readable. Outside open mode, the short answer any
/// refused request gets. In open mode none: such a request has not shown
/// the passphrase, and nothing is said without it (row O4).
pub fn refusal_unread(bad: Bad, open: bool) -> Option<Vec<u8>> {
    refusal(bad).filter(|_| !open)
}

/// The short answer to a request that is refused; none at all to one that
/// came without the passphrase (row O4).
pub fn refusal(bad: Bad) -> Option<Vec<u8>> {
    let status = match bad {
        Bad::NoPhrase => return None,
        Bad::Target => "404 Not Found",
        Bad::Method => "405 Method Not Allowed",
        _ => "400 Bad Request",
    };
    let answer = format!("HTTP/1.1 {status}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    Some(answer.into_bytes())
}

/// Whether a connection that starts with this byte can be HTTPS. Every
/// HTTPS connection starts with a TLS handshake record, whose first byte
/// is 0x16; anything else is taken for plain HTTP.
pub fn is_https_start(first_byte: u8) -> bool {
    first_byte == 0x16
}

/// The answer to a request made in plain HTTP: go to the same place over
/// HTTPS. The address is this program's own, never one the request named.
/// In open mode there is no answer: plain HTTP cannot carry the passphrase
/// safely, and nothing is said without it (row O4).
pub fn https_redirect(host: &str, open: bool) -> Option<Vec<u8>> {
    let answer = format!(
        "HTTP/1.1 307 Temporary Redirect\r\nLocation: https://{host}/\r\n\
         Cache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    );
    (!open).then(|| answer.into_bytes())
}

/// The answer that opens the message channel.
pub fn upgrade_answer(accept: &str) -> Vec<u8> {
    format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n\
         Connection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    )
    .into_bytes()
}
