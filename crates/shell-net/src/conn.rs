//! One connection, from its first byte to its last.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rustls::{ServerConnection, StreamOwned};
use sss_core::channel;
use sss_core::peer::LanPeer;
use sss_core::request::{self, Bad, ChannelKey, Request};
use sss_core::signal::{ConnId, Event};
use sss_core::tuning::{HEAD_MAX, HEAD_WAIT, LAST_WORDS_WAIT, LOOK_AGAIN, WRITE_WAIT};

use crate::talk::talk;
use crate::{Phone, Shared, lock};

pub type Tls = StreamOwned<ServerConnection, TcpStream>;

pub fn serve(stream: TcpStream, peer: LanPeer, shared: &Arc<Shared>) {
    let Ok(session) = ServerConnection::new(shared.tls.clone()) else {
        return;
    };
    let timeouts = stream
        .set_read_timeout(Some(LOOK_AGAIN))
        .and_then(|()| stream.set_write_timeout(Some(WRITE_WAIT)))
        .and_then(|()| stream.set_nodelay(true));
    if timeouts.is_err() {
        return;
    }
    // One wait covers everything up to the end of the request's head, so
    // no way of sending it slowly earns more time (row E8).
    let give_up = Instant::now() + HEAD_WAIT;
    if first_byte(&stream, give_up).is_some_and(|byte| !request::is_https_start(byte)) {
        return redirect_to_https(stream, peer, shared);
    }
    let mut tls = StreamOwned::new(session, stream);
    let (head, rest) = match read_head(&mut tls, give_up) {
        Ok(read) => read,
        Err(why) => {
            let answer = request::refusal_unread(why, shared.phrase.is_some());
            refuse(&mut tls, answer, why, peer, shared);
            return close_gently(&mut tls);
        }
    };
    match request::read(&head, &shared.host, shared.phrase.as_ref()) {
        Ok(Request::Page) => {
            let answer = request::page_answer(&shared.page, &shared.script_hash, &shared.host);
            if tls.write_all(&answer).is_ok() {
                (shared.report)(Event::PageServed { peer });
            }
        }
        Ok(Request::Channel(key)) => return run_channel(&mut tls, rest, &key, peer, shared),
        Err(why) => refuse(&mut tls, request::refusal(why), why, peer, shared),
    }
    close_gently(&mut tls);
}

/// Ends the connection so that what was last written still arrives. Says
/// goodbye, then reads and throws away whatever the phone is still
/// sending: closing with unread bytes waiting would make the system cut
/// the connection short, and the phone could lose the last message.
fn close_gently(tls: &mut Tls) {
    tls.conn.send_close_notify();
    let _ = tls.flush();
    drain(&mut tls.sock);
}

/// Stops sending, then reads and throws away what still arrives, for a
/// moment, until the other side has closed too.
fn drain(stream: &mut TcpStream) {
    let _ = stream.shutdown(Shutdown::Write);
    let give_up = Instant::now() + LAST_WORDS_WAIT;
    let mut thrown_away = [0u8; 2048];
    while Instant::now() < give_up {
        match stream.read(&mut thrown_away) {
            Ok(0) => return,
            Ok(_) => {}
            Err(e) if waiting(&e) => {}
            Err(_) => return,
        }
    }
}

/// Looks at the first byte the phone sends without taking it. `None` when
/// none comes in time, or the connection ends or fails first; what follows
/// then finds that out for itself and reports it.
fn first_byte(stream: &TcpStream, give_up: Instant) -> Option<u8> {
    let mut byte = [0u8];
    while Instant::now() < give_up {
        match stream.peek(&mut byte) {
            Ok(1) => return Some(byte[0]),
            Err(e) if waiting(&e) => {}
            _ => return None,
        }
    }
    None
}

/// Answers a request made in plain HTTP by pointing at the same address
/// over HTTPS. The request itself is not read, only thrown away.
fn redirect_to_https(mut stream: TcpStream, peer: LanPeer, shared: &Shared) {
    if let Some(answer) = request::https_redirect(&shared.host, shared.phrase.is_some()) {
        let _ = stream.write_all(&answer);
    }
    (shared.report)(Event::BadRequest { peer, why: Bad::NotHttps });
    drain(&mut stream);
}

/// Reports a request that is refused, and answers it if there is an
/// answer to give.
fn refuse(tls: &mut Tls, answer: Option<Vec<u8>>, why: Bad, peer: LanPeer, shared: &Shared) {
    if let Some(answer) = answer {
        let _ = tls.write_all(&answer);
    }
    (shared.report)(Event::BadRequest { peer, why });
}

/// Whether a read failed only because nothing has arrived yet, or because
/// the system broke off to do something else; either way, try again.
pub fn waiting(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted)
}

/// Reads up to the blank line that ends the request head. Gives the head
/// and whatever came after it, or why there is no head to give: too long,
/// too slow, or nothing this program can read.
fn read_head(tls: &mut Tls, give_up: Instant) -> Result<(Vec<u8>, Vec<u8>), Bad> {
    let mut got = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        if let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") {
            let rest = got.split_off(end + 4);
            return Ok((got, rest));
        }
        if got.len() > HEAD_MAX {
            return Err(Bad::TooLong);
        }
        // Looked at on every pass: a phone that drips one byte at a time
        // gets no longer than one that sends nothing.
        if Instant::now() >= give_up {
            return Err(Bad::TooSlow);
        }
        match tls.read(&mut chunk) {
            Ok(0) => return Err(Bad::Unreadable),
            Ok(n) => got.extend_from_slice(&chunk[..n]),
            Err(e) if waiting(&e) => {}
            Err(_) => return Err(Bad::Unreadable),
        }
    }
}

/// A channel from its opening to its close.
fn run_channel(tls: &mut Tls, rest: Vec<u8>, key: &ChannelKey, peer: LanPeer, shared: &Shared) {
    if let Some((conn, phone)) = open_channel(tls, key, peer, shared) {
        let ended = talk(tls, rest, conn, &phone, shared);
        (shared.report)(Event::PhoneGone { conn });
        // The phone counts as seen out only when its last message is
        // safely away: quitting waits for that (row C6). A connection
        // that has already failed has nobody left to see out.
        if ended.is_ok() {
            close_gently(tls);
        }
        lock(&shared.phones).remove(&conn);
    } else {
        close_gently(tls);
    }
}

/// Answers the request for a channel and tells the desk a phone is
/// asking. `None` if the answer could not be sent.
fn open_channel(
    tls: &mut Tls,
    key: &ChannelKey,
    peer: LanPeer,
    shared: &Shared,
) -> Option<(ConnId, Arc<Phone>)> {
    let source = channel::accept_source(key);
    let sum =
        aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY, source.as_bytes());
    let mut sha1 = [0u8; 20];
    sha1.copy_from_slice(sum.as_ref());
    tls.write_all(&request::upgrade_answer(&channel::accept_value(sha1))).ok()?;
    let conn = ConnId(shared.next_conn.fetch_add(1, Ordering::SeqCst));
    let phone = Arc::new(Phone { mailbox: Default::default(), hang_up: AtomicBool::new(false) });
    lock(&shared.phones).insert(conn, phone.clone());
    (shared.report)(Event::Ask { conn, peer });
    Some((conn, phone))
}
