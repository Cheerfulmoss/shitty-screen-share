//! One connection, from its first byte to its last.

use std::io::{self, ErrorKind, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use rustls::{ServerConnection, StreamOwned};
use sss_core::channel::{self, FromPhone};
use sss_core::peer::LanPeer;
use sss_core::request::{self, Bad, ChannelKey, Request};
use sss_core::signal::{ConnId, Event};
use sss_core::tuning::{HEAD_MAX, HEAD_WAIT, WRITE_WAIT};

use crate::mailbox::Mailbox;
use crate::{Phone, Shared, lock};

type Tls = StreamOwned<ServerConnection, TcpStream>;

/// How long one wait for bytes from the phone lasts before the mailbox is
/// looked at again. It is the most a message to the phone waits to leave.
const LOOK_AGAIN: Duration = Duration::from_millis(5);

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
    let mut tls = StreamOwned::new(session, stream);
    let Some((head, rest)) = read_head(&mut tls, peer, shared) else {
        return;
    };
    match request::read(&head, &shared.host) {
        Ok(Request::Page) => {
            let answer = request::page_answer(&shared.page, &shared.script_hash, &shared.host);
            if tls.write_all(&answer).is_ok() {
                (shared.report)(Event::PageServed { peer });
            }
        }
        Ok(Request::Channel(key)) => run_channel(&mut tls, rest, &key, peer, shared),
        Err(why) => refuse(&mut tls, why, peer, shared),
    }
    tls.conn.send_close_notify();
    let _ = tls.flush();
}

fn refuse(tls: &mut Tls, why: Bad, peer: LanPeer, shared: &Shared) {
    let _ = tls.write_all(&request::refusal(why));
    (shared.report)(Event::BadRequest { peer, why });
}

fn waiting(error: &io::Error) -> bool {
    matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut)
}

/// Reads up to the blank line that ends the request head. Gives the head
/// and whatever came after it. `None` when the phone sent too much, too
/// slowly, or nothing this program can read.
fn read_head(tls: &mut Tls, peer: LanPeer, shared: &Shared) -> Option<(Vec<u8>, Vec<u8>)> {
    let give_up = Instant::now() + HEAD_WAIT;
    let mut got = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        if let Some(end) = got.windows(4).position(|w| w == b"\r\n\r\n") {
            let rest = got.split_off(end + 4);
            return Some((got, rest));
        }
        if got.len() > HEAD_MAX {
            refuse(tls, Bad::TooLong, peer, shared);
            return None;
        }
        match tls.read(&mut chunk) {
            Ok(0) => return None,
            Ok(n) => got.extend_from_slice(&chunk[..n]),
            Err(e) if waiting(&e) && Instant::now() < give_up => {}
            Err(_) => return None,
        }
    }
}

fn run_channel(tls: &mut Tls, rest: Vec<u8>, key: &ChannelKey, peer: LanPeer, shared: &Shared) {
    let source = channel::accept_source(key);
    let sum = aws_lc_rs::digest::digest(
        &aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY,
        source.as_bytes(),
    );
    let mut sha1 = [0u8; 20];
    sha1.copy_from_slice(sum.as_ref());
    if tls
        .write_all(&request::upgrade_answer(&channel::accept_value(sha1)))
        .is_err()
    {
        return;
    }
    let conn = ConnId(shared.next_conn.fetch_add(1, Ordering::SeqCst));
    let phone = Arc::new(Phone {
        mailbox: Default::default(),
        hang_up: AtomicBool::new(false),
    });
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
    loop {
        // Looked at before the mailbox: whoever hangs up has already put
        // the last message in, so it is still sent.
        let hanging_up = phone.hang_up.load(Ordering::SeqCst);
        send_waiting(tls, &phone.mailbox)?;
        if hanging_up {
            return tls.write_all(&channel::close());
        }
        while let Some((frame, used)) = take(&got, conn, shared)? {
            got.drain(..used);
            match frame {
                FromPhone::Message(bytes) => (shared.report)(Event::FromPhone { conn, bytes }),
                FromPhone::Ping(payload) => tls.write_all(&channel::pong(&payload))?,
                FromPhone::Pong => {}
                FromPhone::Close => return tls.write_all(&channel::close()),
            }
        }
        match tls.read(&mut chunk) {
            Ok(0) => return Ok(()),
            Ok(n) => got.extend_from_slice(&chunk[..n]),
            Err(e) if waiting(&e) => {}
            Err(e) => return Err(e),
        }
    }
}

fn send_waiting(tls: &mut Tls, mailbox: &std::sync::Mutex<Mailbox>) -> io::Result<()> {
    let waiting = lock(mailbox).take_all();
    for message in &waiting {
        tls.write_all(&channel::message(message.bytes()))?;
    }
    if waiting.is_empty() {
        Ok(())
    } else {
        tls.flush()
    }
}

/// The next whole frame, or an error once the phone breaks the framing.
fn take(got: &[u8], conn: ConnId, shared: &Shared) -> io::Result<Option<(FromPhone, usize)>> {
    channel::take(got).map_err(|violation| {
        (shared.report)(Event::ChannelBroken { conn });
        io::Error::other(format!(
            "the phone broke the channel's framing: {violation:?}"
        ))
    })
}
