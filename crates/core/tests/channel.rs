//! Design 01, row E3: the channel's framing. Test vectors are from
//! RFC 4648 (base64) and RFC 6455 (the handshake and the masked "Hello").

use std::time::Duration;

use sss_core::channel::{
    FromPhone, Pulse, Violation, accept_source, accept_value, base64, close, message, ping,
    ping_numbered, pong, pulse, take,
};
use sss_core::request::ChannelKey;

// BREAK: padding is left off, or the alphabet is wrong.
#[test]
fn base64_matches_the_standard_vectors() {
    let pairs = [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foob", "Zm9vYg=="),
        ("fooba", "Zm9vYmE="),
        ("foobar", "Zm9vYmFy"),
    ];
    for (plain, coded) in pairs {
        assert_eq!(base64(plain.as_bytes()), coded);
    }
    assert_eq!(base64(&[0xFB, 0xFF]), "+/8=");
}

// The handshake example in RFC 6455, section 1.3.
// BREAK: the fixed text added to the key is wrong.
#[test]
fn the_handshake_matches_the_standard_example() {
    let key = ChannelKey::new("dGhlIHNhbXBsZSBub25jZQ==").unwrap();
    assert_eq!(accept_source(&key), "dGhlIHNhbXBsZSBub25jZQ==258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let sha1 = [
        0xb3, 0x7a, 0x4f, 0x2c, 0xc0, 0x62, 0x4f, 0x16, 0x90, 0xf6, 0x46, 0x06, 0xcf, 0x38, 0x59,
        0x45, 0xb2, 0xbe, 0xc4, 0xea,
    ];
    assert_eq!(accept_value(sha1), "s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
}

const HELLO: [u8; 11] = [0x82, 0x85, 0x37, 0xfa, 0x21, 0x3d, 0x7f, 0x9f, 0x4d, 0x51, 0x58];

// RFC 6455, section 5.7: a masked "Hello", here as a binary message.
// BREAK: the payload is not unmasked, or the mask is applied from the wrong byte.
#[test]
fn a_masked_message_is_unmasked() {
    assert_eq!(take(&HELLO), Ok(Some((FromPhone::Message(b"Hello".to_vec()), 11))));
}

// BREAK: a frame is handed over before all of it has arrived.
#[test]
fn a_frame_that_has_not_all_arrived_waits() {
    for cut in 0..HELLO.len() {
        assert_eq!(take(&HELLO[..cut]), Ok(None), "cut at {cut}");
    }
}

// BREAK: the count of bytes used is wrong, so the next frame is misread.
#[test]
fn two_frames_are_taken_one_after_the_other() {
    let mut both = HELLO.to_vec();
    both.extend_from_slice(&[0x89, 0x81, 1, 2, 3, 4, b'p' ^ 1]);
    let (first, used) = take(&both).unwrap().unwrap();
    assert_eq!(first, FromPhone::Message(b"Hello".to_vec()));
    assert_eq!(take(&both[used..]), Ok(Some((FromPhone::Ping(b"p".to_vec()), 7))));
}

// Row E3: anything but the one shape is refused.
// BREAK: one of these checks is removed (each line has its own break).
#[test]
fn frames_of_any_other_shape_are_refused() {
    let masked_empty = |first: u8| [first, 0x80, 0, 0, 0, 0];
    assert_eq!(take(&[0x82, 0x05, b'H', b'e', b'l', b'l', b'o']), Err(Violation::NotMasked));
    assert_eq!(take(&masked_empty(0x02)), Err(Violation::Fragmented));
    assert_eq!(take(&masked_empty(0x80)), Err(Violation::Fragmented));
    assert_eq!(take(&masked_empty(0x81)), Err(Violation::Text));
    assert_eq!(take(&masked_empty(0xC2)), Err(Violation::ReservedBits));
    assert_eq!(take(&masked_empty(0x83)), Err(Violation::UnknownKind));
    assert_eq!(take(&[0x82, 0xFE, 0, 126]), Err(Violation::TooLong));
    assert_eq!(take(&[0x82, 0xFF, 0, 0]), Err(Violation::TooLong));
}

// BREAK: close and pong frames from the phone are taken for messages.
#[test]
fn close_and_pong_are_told_apart_from_messages() {
    assert_eq!(take(&[0x88, 0x80, 0, 0, 0, 0]), Ok(Some((FromPhone::Close, 6))));
    assert_eq!(take(&[0x8A, 0x80, 0, 0, 0, 0]), Ok(Some((FromPhone::Pong(vec![]), 6))));
    let numbered = take(&[0x8A, 0x82, 1, 1, 1, 1, 6, 8]);
    assert_eq!(numbered, Ok(Some((FromPhone::Pong(vec![7, 9]), 8))));
}

// RFC 6455, section 5.2: lengths up to 125 fit in one byte; up to 65535 take
// the marker 126 and two bytes; longer take the marker 127 and eight bytes.
// BREAK: the wrong length form is used at 126 or at 65536.
#[test]
fn frames_to_the_phone_carry_their_length_in_the_right_form() {
    assert_eq!(message(b"Hello"), [&[0x82, 5][..], b"Hello"].concat());
    assert_eq!(message(&[7; 125])[..2], [0x82, 125]);
    assert_eq!(message(&[7; 126])[..4], [0x82, 126, 0, 126]);
    assert_eq!(message(&[7; 65_535])[..4], [0x82, 126, 0xFF, 0xFF]);
    let long = message(&vec![7; 65_536]);
    assert_eq!(long[..10], [0x82, 127, 0, 0, 0, 0, 0, 1, 0, 0]);
    assert_eq!(long.len(), 65_546);
    assert_eq!(close(), [0x88, 2, 0x03, 0xE8]);
    assert_eq!(pong(b"p"), [0x8A, 1, b'p']);
    assert_eq!(ping(), [0x89, 0]);
    assert_eq!(ping_numbered(258), [0x89, 4, 0, 0, 1, 2]);
}

// "Numbers": the phone is asked every 2 seconds whether it is still
// there, and counts as gone after 6 seconds of silence. Silence wins over
// asking: a phone that is gone is not asked again.
// BREAK: a silent phone is never counted gone, or is asked without pause.
#[test]
fn a_silent_phone_is_asked_and_then_counted_gone() {
    let s = Duration::from_millis;
    assert_eq!(pulse(s(0), s(0)), Pulse::Wait);
    assert_eq!(pulse(s(1999), s(1999)), Pulse::Wait);
    assert_eq!(pulse(s(1999), s(2000)), Pulse::Ask);
    assert_eq!(pulse(s(5999), s(100)), Pulse::Wait);
    assert_eq!(pulse(s(5999), s(2000)), Pulse::Ask);
    assert_eq!(pulse(s(6000), s(100)), Pulse::Gone);
    assert_eq!(pulse(s(6000), s(2000)), Pulse::Gone);
}
