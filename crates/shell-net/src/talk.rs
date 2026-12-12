//! A channel while it is open: messages carried both ways.

use std::io::{self, Read, Write};
use std::time::Instant;

use sss_core::channel::{self, FromPhone, Pulse};
use sss_core::signal::{ConnId, Event};
use sss_core::tuning::{LAST_WORDS_WAIT, LOOK_AGAIN, PICTURE_UNANSWERED_MAX};

use std::sync::atomic::Ordering;

use crate::conn::{Tls, waiting};
use crate::mailbox::Mailbox;
use crate::{Phone, Shared, lock};

/// The picture the phone has not yet said it has: its number and when it
/// went. Only the answer that carries that number counts. An answer to an
/// earlier picture, or to the question whether the phone is still there,
/// frees nothing, or pictures would pile up after one slow moment.
#[derive(Default)]
struct Unanswered {
    number: u32,
    since: Option<Instant>,
}

impl Unanswered {
    /// Whether another picture may go: the last was answered for, or the
    /// phone has had long enough to.
    fn free(&self) -> bool {
        self.since.is_none_or(|sent| sent.elapsed() >= PICTURE_UNANSWERED_MAX)
    }

    /// Mutates: a picture is going now. Gives the number to ask with.
    fn sent(&mut self) -> u32 {
        self.number = self.number.wrapping_add(1);
        self.since = Some(Instant::now());
        self.number
    }

    fn answered(&mut self, payload: &[u8]) {
        if payload == self.number.to_be_bytes() {
            self.since = None;
        }
    }
}

/// Carries messages both ways until either side ends it.
pub fn talk(
    tls: &mut Tls,
    mut got: Vec<u8>,
    conn: ConnId,
    phone: &Phone,
    shared: &Shared,
) -> io::Result<()> {
    let (mut heard, mut asked) = (Instant::now(), Instant::now());
    let mut unanswered = Unanswered::default();
    loop {
        if shared.shut.load(Ordering::SeqCst) {
            return Ok(());
        }
        // Looked at before the mailbox: whoever hangs up has already put
        // the last message in, so it is still sent.
        let hanging_up = phone.hang_up.load(Ordering::SeqCst);
        send_waiting(tls, &phone.mailbox, hanging_up, &mut unanswered)?;
        if hanging_up {
            return tls.write_all(&channel::close());
        }
        match hear(tls, &mut got, conn, shared, &mut unanswered)? {
            Heard::Carry => {}
            Heard::Closed => return tls.write_all(&channel::close()),
            Heard::Broken => return last_words(tls, phone),
        }
        // Read before asking whether the phone is still there: after a
        // slow write its answers may be waiting to be read.
        let open = read_more(tls, &mut got, &mut heard)?;
        if !open || !still_there(tls, heard, &mut asked)? {
            return Ok(());
        }
    }
}

/// Takes in what has arrived, noting when. False once the phone has
/// closed the connection.
fn read_more(tls: &mut Tls, got: &mut Vec<u8>, heard: &mut Instant) -> io::Result<bool> {
    let mut chunk = [0u8; 2048];
    match tls.read(&mut chunk) {
        Ok(0) => return Ok(false),
        Ok(n) => {
            *heard = Instant::now();
            got.extend_from_slice(&chunk[..n]);
        }
        Err(e) if waiting(&e) => {}
        Err(e) => return Err(e),
    }
    Ok(true)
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
    unanswered: &mut Unanswered,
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
            FromPhone::Pong(payload) => unanswered.answered(&payload),
            FromPhone::Close => return Ok(Heard::Closed),
        }
    }
}

/// Sends what is waiting. A picture goes only when the phone has answered
/// for the last one, or has had long enough to, or `whatever`. After a
/// picture the phone is asked whether it has it.
fn send_waiting(
    tls: &mut Tls,
    mailbox: &std::sync::Mutex<Mailbox>,
    whatever: bool,
    unanswered: &mut Unanswered,
) -> io::Result<()> {
    let waiting = lock(mailbox).take(unanswered.free() || whatever);
    let mut pictured = false;
    for message in &waiting {
        tls.write_all(&channel::message(message.bytes()))?;
        pictured |= message.is_picture();
    }
    if pictured {
        tls.write_all(&channel::ping_numbered(unanswered.sent()))?;
    }
    if waiting.is_empty() { Ok(()) } else { tls.flush() }
}

/// After the phone has broken the framing: reads nothing more from it,
/// waits a moment for whatever it is still to be told, sends that, and
/// closes.
fn last_words(tls: &mut Tls, phone: &Phone) -> io::Result<()> {
    let give_up = Instant::now() + LAST_WORDS_WAIT;
    while !phone.hang_up.load(Ordering::SeqCst) && Instant::now() < give_up {
        std::thread::sleep(LOOK_AGAIN);
    }
    send_waiting(tls, &phone.mailbox, true, &mut Unanswered::default())?;
    tls.write_all(&channel::close())
}
