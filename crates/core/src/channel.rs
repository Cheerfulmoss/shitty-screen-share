//! The message channel's framing (WebSocket, RFC 6455), cut down to the one
//! shape each way that this program uses (row E3). Everything here is pure.

use std::time::Duration;

use crate::request::ChannelKey;
use crate::tuning::{PHONE_SILENCE_MAX, PING_EVERY};

/// The text whose SHA-1 sum proves to the browser that its key was read.
pub fn accept_source(key: &ChannelKey) -> String {
    format!("{}258EAFA5-E914-47DA-95CA-C5AB0DC85B11", key.as_str())
}

/// The value of the accept header, from the SHA-1 sum of `accept_source`.
pub fn accept_value(sha1: [u8; 20]) -> String {
    base64(&sha1)
}

/// Standard base64 with padding.
pub fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        let letter = |shift: u32| ALPHABET[(n >> shift & 63) as usize] as char;
        out.push(letter(18));
        out.push(letter(12));
        out.push(if chunk.len() > 1 { letter(6) } else { '=' });
        out.push(if chunk.len() > 2 { letter(0) } else { '=' });
    }
    out
}

/// One frame from the phone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FromPhone {
    Message(Vec<u8>),
    Ping(Vec<u8>),
    /// The answer to a ping, carrying what the ping carried.
    Pong(Vec<u8>),
    Close,
}

/// Why bytes from the phone are not a frame this program takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Violation {
    Fragmented,
    ReservedBits,
    Text,
    UnknownKind,
    NotMasked,
    TooLong,
}

/// The longest payload a frame from the phone may carry.
pub const FROM_PHONE_MAX: usize = 125;

/// Takes one whole frame off the front of `buf`, giving the frame and how
/// many bytes it used. `Ok(None)` means more bytes are needed.
pub fn take(buf: &[u8]) -> Result<Option<(FromPhone, usize)>, Violation> {
    let (Some(&first), Some(&second)) = (buf.first(), buf.get(1)) else {
        return Ok(None);
    };
    if first & 0x70 != 0 {
        return Err(Violation::ReservedBits);
    }
    let kind = first & 0x0F;
    if first & 0x80 == 0 || kind == 0 {
        return Err(Violation::Fragmented);
    }
    if second & 0x80 == 0 {
        return Err(Violation::NotMasked);
    }
    let length = usize::from(second & 0x7F);
    if length > FROM_PHONE_MAX {
        return Err(Violation::TooLong);
    }
    let Some(rest) = buf.get(2..6 + length) else {
        return Ok(None);
    };
    let (mask, hidden) = rest.split_at(4);
    let payload = hidden.iter().zip(mask.iter().cycle()).map(|(b, m)| b ^ m).collect();
    let frame = match kind {
        0x1 => return Err(Violation::Text),
        0x2 => FromPhone::Message(payload),
        0x8 => FromPhone::Close,
        0x9 => FromPhone::Ping(payload),
        0xA => FromPhone::Pong(payload),
        _ => return Err(Violation::UnknownKind),
    };
    Ok(Some((frame, 6 + length)))
}

const BINARY: u8 = 0x2;
const CLOSE: u8 = 0x8;
const PING: u8 = 0x9;
const PONG: u8 = 0xA;

/// A whole frame to the phone carrying `payload` as one binary message.
pub fn message(payload: &[u8]) -> Vec<u8> {
    frame(BINARY, payload)
}

/// The question whether the phone is still there. A browser answers it
/// by itself.
pub fn ping() -> Vec<u8> {
    frame(PING, &[])
}

/// The question whether the phone has the picture just sent, numbered so
/// that its answer can be told from the answer to any other ping.
pub fn ping_numbered(number: u32) -> Vec<u8> {
    frame(PING, &number.to_be_bytes())
}

/// What to do about a phone that may have gone without a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pulse {
    Wait,
    Ask,
    Gone,
}

/// Decides that from how long ago the phone was last heard and last
/// asked. Pure.
pub fn pulse(since_heard: Duration, since_asked: Duration) -> Pulse {
    if since_heard >= PHONE_SILENCE_MAX {
        Pulse::Gone
    } else if since_asked >= PING_EVERY {
        Pulse::Ask
    } else {
        Pulse::Wait
    }
}

/// The answer to a ping.
pub fn pong(payload: &[u8]) -> Vec<u8> {
    frame(PONG, payload)
}

/// The frame that closes the channel in the ordinary way.
pub fn close() -> Vec<u8> {
    frame(CLOSE, &1000u16.to_be_bytes())
}

fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 10);
    out.push(0x80 | kind);
    match payload.len() {
        n @ 0..=125 => out.push(n as u8),
        n @ 126..=65_535 => {
            out.push(126);
            out.extend_from_slice(&(n as u16).to_be_bytes());
        }
        n => {
            out.push(127);
            out.extend_from_slice(&(n as u64).to_be_bytes());
        }
    }
    out.extend_from_slice(payload);
    out
}
