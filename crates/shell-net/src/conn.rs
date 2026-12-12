//! One connection, from its first byte to its last.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{Shutdown, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use rustls::{ServerConnection, StreamOwned};
use sss_core::channel::{self, FromPhone, Pulse};
use sss_core::peer::LanPeer;
use sss_core::request::{self, Bad, ChannelKey, Request};
use sss_core::signal::{ConnId, Event};
use sss_core::tuning::{
    HEAD_MAX, HEAD_WAIT, LAST_WORDS_WAIT, LOOK_AGAIN, PICTURE_UNANSWERED_MAX, WRITE_WAIT,
};

use crate::mailbox::Mailbox;
use crate::{Phone, Shared, lock};

type Tls = StreamOwned<ServerConnection, TcpStream>;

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
            return refuse(&mut tls, answer, why, peer, shared);
        }
    };
    match request::read(&head, &shared.host, shared.phrase.as_ref()) {
        Ok(Request::Page) => {
            let answer = request::page_answer(&shared.page, &shared.script_hash, &shared.host);
            if tls.write_all(&answer).is_ok() {
                (shared.report)(Event::PageServed { peer });
            }
        }
        Ok(Request::Channel(key)) => run_channel(&mut tls, rest, &key, peer, shared),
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
fn waiting(error: &io::Error) -> bool {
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

fn run_channel(tls: &mut Tls, rest: Vec<u8>, key: &ChannelKey, peer: LanPeer, shared: &Shared) {
    let source = channel::accept_source(key);
    let sum =
        aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY, source.as_bytes());
    let mut sha1 = [0u8; 20];
    sha1.copy_from_slice(sum.as_ref());
    if tls.write_all(&request::upgrade_answer(&channel::accept_value(sha1))).is_err() {
        return;
    }
    let conn = ConnId(shared.next_conn.fetch_add(1, Ordering::SeqCst));
    let phone = Arc::new(Phone { mailbox: Default::default(), hang_up: AtomicBool::new(false) });
    lock(&shared.phones).insert(conn, phone.clone());
    (shared.report)(Event::Ask { conn, peer });
    let _ = talk(tls, rest, conn, &phone, shared);
    lock(&shared.phones).remove(&conn);
    (shared.report)(Event::PhoneGone { conn });
}

/// Carries messages both ways until either side ends it.
fn talk(
    tls: &mut Tls,
    mut got: Vec<u8>,
    conn: ConnId,
    phone: &Phone,
    shared: &Shared,
) -> io::Result<()> {
    let mut chunk = [0u8; 2048];
    let (mut heard, mut asked) = (Instant::now(), Instant::now());
    // When the last picture went, until the phone has said it has it.
    let mut unanswered: Option<Instant> = None;
    loop {
        if shared.shut.load(Ordering::SeqCst) {
            return Ok(());
        }
        // Looked at before the mailbox: whoever hangs up has already put
        // the last message in, so it is still sent.
        let hanging_up = phone.hang_up.load(Ordering::SeqCst);
        let free = unanswered.is_none_or(|sent| sent.elapsed() >= PICTURE_UNANSWERED_MAX);
        if send_waiting(tls, &phone.mailbox, free || hanging_up)? {
            unanswered = Some(Instant::now());
        }
        if hanging_up {
            return tls.write_all(&channel::close());
        }
        match hear(tls, &mut got, conn, shared, &mut unanswered)? {
            Heard::Carry => {}
            Heard::Closed => return tls.write_all(&channel::close()),
            Heard::Broken => return last_words(tls, phone),
        }
        if !still_there(tls, heard, &mut asked)? {
            return Ok(());
        }
        match tls.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(n) => {
                heard = Instant::now();
                got.extend_from_slice(&chunk[..n]);
            }
            Err(e) if waiting(&e) => {}
            Err(e) => return Err(e),
        }
    }
}

/// Whether the phone still counts as there, asking it when it is time
/// to. A phone that left without a word (Wi-Fi gone) is only ever noticed
/// by its silence.
fn still_there(tls: &mut Tls, heard: Instant, asked: &mut Instant) -> io::Result<bool> {
    match channel::pulse(heard.elapsed(), asked.elapsed()) {
        Pulse::Gone => return Ok(false),
        Pulse::Ask => {
            tls.write_all(&channel::ping())?;
            tls.flush()?;
            *asked = Instant::now();
        }
        Pulse::Wait => {}
    }
    Ok(true)
}

enum Heard {
    Carry,
    Closed,
    Broken,
}

/// Hands on every whole frame that has arrived.
fn hear(
    tls: &mut Tls,
    got: &mut Vec<u8>,
    conn: ConnId,
    shared: &Shared,
    unanswered: &mut Option<Instant>,
) -> io::Result<Heard> {
    loop {
        let (frame, used) = match channel::take(got) {
            Ok(Some(taken)) => taken,
            Ok(None) => return Ok(Heard::Carry),
            Err(_) => {
                (shared.report)(Event::ChannelBroken { conn });
                return Ok(Heard::Broken);
            }
        };
        got.drain(..used);
        match frame {
            FromPhone::Message(bytes) => (shared.report)(Event::FromPhone { conn, bytes }),
            FromPhone::Ping(payload) => tls.write_all(&channel::pong(&payload))?,
            FromPhone::Pong => *unanswered = None,
            FromPhone::Close => return Ok(Heard::Closed),
        }
    }
}

/// Sends what is waiting, a picture only `with_picture`. After a picture
/// the phone is asked whether it has it; says whether one was sent.
fn send_waiting(
    tls: &mut Tls,
    mailbox: &std::sync::Mutex<Mailbox>,
    with_picture: bool,
) -> io::Result<bool> {
    let waiting = lock(mailbox).take(with_picture);
    let mut pictured = false;
    for message in &waiting {
        tls.write_all(&channel::message(message.bytes()))?;
        pictured |= message.is_picture();
    }
    if pictured {
        tls.write_all(&channel::ping())?;
    }
    if !waiting.is_empty() {
        tls.flush()?;
    }
    Ok(pictured)
}

/// After the phone has broken the framing: reads nothing more from it,
/// waits a moment for whatever it is still to be told, sends that, and
/// closes.
fn last_words(tls: &mut Tls, phone: &Phone) -> io::Result<()> {
    let give_up = Instant::now() + LAST_WORDS_WAIT;
    while !phone.hang_up.load(Ordering::SeqCst) && Instant::now() < give_up {
        std::thread::sleep(LOOK_AGAIN);
    }
    send_waiting(tls, &phone.mailbox, true)?;
    tls.write_all(&channel::close())
}
