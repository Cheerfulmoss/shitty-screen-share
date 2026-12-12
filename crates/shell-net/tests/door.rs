//! Design 01 at the door: rows A2, E1, E2 and the channel, over real HTTPS
//! on the loopback address.

mod common;

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

use common::{loopback, open};
use sss_core::channel::base64;
use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::peer::{Net, TurnedAway};
use sss_core::request::Bad;
use sss_core::signal::{Action, Event, Moment};
use sss_core::tuning::{CONNECTIONS_MAX, HEAD_MAX, HEAD_WAIT};
use sss_shell_net::Door;
use sss_test_phone::{read_frame, read_to_close, send_message};

const LOCAL: IpAddr = IpAddr::V4(Ipv4Addr::LOCALHOST);

/// Lets a desk decide and carries out what it says about the door.
fn decide(desk: &mut Desk, door: &Door, event: Event) {
    for action in desk.handle(event, Moment(Duration::ZERO)) {
        match action {
            Action::Tell { conn, message } => door.tell(conn, message),
            Action::HangUp { conn } => door.hang_up(conn),
            _ => {}
        }
    }
}

// Row A2: a peer outside our networks is closed at once and gets nothing.
// BREAK: the door serves a peer the core turned away.
#[test]
fn a_stranger_is_closed_without_an_answer() {
    let elsewhere = Net::new(Ipv4Addr::new(192, 168, 50, 1), 24).unwrap();
    let fixture = open(vec![elsewhere]);
    let mut stream = fixture.tcp();
    let _ = stream.write_all(b"GET / HTTP/1.1\r\n\r\n");
    assert_eq!(read_to_close(&mut stream), "");
    let event = fixture.next_event();
    let why = TurnedAway::NotOnOurNetworks;
    assert!(matches!(event, Event::TurnedAway { addr, why: w } if addr == LOCAL && w == why));
}

// Row E1, "Page": the page is served with its script's own fingerprint.
// BREAK: the fingerprint in the answer is not the script's.
#[test]
fn the_page_is_served_with_its_scripts_fingerprint() {
    let fixture = open(vec![loopback()]);
    let answer = fixture.ask(&fixture.page_request());
    let (head, body) = answer.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
    let script = body
        .split_once("<script>")
        .unwrap()
        .1
        .split_once("</script>")
        .unwrap()
        .0;
    assert!(script.contains("new WebSocket"));
    let sum = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, script.as_bytes());
    assert!(
        head.contains(&format!("script-src 'sha256-{}'", base64(sum.as_ref()))),
        "{head}"
    );
    assert!(head.contains(&format!("connect-src wss://{}", fixture.door.host())));
    assert!(matches!(fixture.next_event(), Event::PageServed { peer } if peer.addr() == LOCAL));
}

// Rows E1, E2: anything else is refused, reported, and the door closes.
// BREAK: a refused request is not reported, or is answered with the page.
#[test]
fn other_requests_are_refused_and_reported() {
    let fixture = open(vec![loopback()]);
    let host = fixture.door.host().to_owned();
    let answer = fixture.ask(&format!("GET /secret HTTP/1.1\r\nHost: {host}\r\n\r\n"));
    assert!(answer.starts_with("HTTP/1.1 404 "), "{answer}");
    assert!(matches!(
        fixture.next_event(),
        Event::BadRequest {
            why: Bad::Target,
            ..
        }
    ));
    let answer = fixture.ask("GET / HTTP/1.1\r\nHost: evil.example\r\n\r\n");
    assert!(answer.starts_with("HTTP/1.1 400 "), "{answer}");
    assert!(matches!(
        fixture.next_event(),
        Event::BadRequest { why: Bad::Host, .. }
    ));
}

// Row E2: a head that never ends is cut off at its limit.
// BREAK: the door keeps reading a head past its limit.
#[test]
fn an_endless_head_is_cut_off() {
    let fixture = open(vec![loopback()]);
    let mut phone = fixture.phone();
    let endless = format!("GET / HTTP/1.1\r\nX: {}", "a".repeat(HEAD_MAX + 4096));
    let _ = phone.write_all(endless.as_bytes());
    assert!(matches!(
        fixture.next_event(),
        Event::BadRequest {
            why: Bad::TooLong,
            ..
        }
    ));
    assert!(read_to_close(&mut phone).starts_with("HTTP/1.1 400 "));
}

// Row E2, "Numbers": a phone that sends nothing is let go after HEAD_WAIT.
// BREAK: a silent connection is held open for ever.
#[test]
fn a_silent_connection_is_let_go() {
    let fixture = open(vec![loopback()]);
    let mut phone = fixture.phone();
    phone.write_all(b"GET / HTTP/1.1\r\n").unwrap();
    let began = Instant::now();
    assert_eq!(read_to_close(&mut phone), "");
    let took = began.elapsed();
    assert!(
        took >= HEAD_WAIT - Duration::from_millis(200),
        "closed after only {took:?}"
    );
    assert!(
        took < HEAD_WAIT + Duration::from_secs(2),
        "closed only after {took:?}"
    );
}

// "How it is put together": HTTPS only.
// BREAK: a request sent without HTTPS is answered.
#[test]
fn a_request_without_https_gets_no_page() {
    let fixture = open(vec![loopback()]);
    let mut stream = fixture.tcp();
    let _ = stream.write_all(fixture.page_request().as_bytes());
    let answer = read_to_close(&mut stream);
    assert!(!answer.contains("HTTP/1.1"), "{answer}");
    fixture.no_event_for(Duration::from_millis(300));
}

// Row E1 and the channel: asking, a status out, an input in, hanging up.
// BREAK: a message to the phone is lost when the door hangs up right after it.
#[test]
fn the_channel_carries_messages_both_ways_and_ends_cleanly() {
    let fixture = open(vec![loopback()]);
    let mut desk = Desk::new();
    let mut phone = fixture.channel();
    let Event::Ask { conn, peer } = fixture.next_event() else {
        panic!("no ask")
    };
    assert_eq!(peer.addr(), LOCAL);
    decide(&mut desk, &fixture.door, Event::Ask { conn, peer });
    assert_eq!(read_frame(&mut phone), (2, vec![2, 1]));
    send_message(&mut phone, &[1, 0, 0, 0, 0]);
    let event = fixture.next_event();
    assert!(
        matches!(&event, Event::FromPhone { conn: c, bytes } if *c == conn && bytes == &[1, 0, 0, 0, 0]),
        "{event:?}"
    );
    decide(&mut desk, &fixture.door, Event::Typed(Word::Deny));
    assert_eq!(read_frame(&mut phone), (2, vec![2, 10]));
    assert_eq!(read_frame(&mut phone), (8, vec![0x03, 0xE8]));
    let mut after = Vec::new();
    let _ = phone.read_to_end(&mut after);
    assert_eq!(after, []);
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn: c } if c == conn));
}

// Row E3 at the door: a frame of the wrong shape breaks the channel.
// BREAK: a broken frame is skipped and the channel carries on.
#[test]
fn a_frame_of_the_wrong_shape_breaks_the_channel() {
    let fixture = open(vec![loopback()]);
    let mut phone = fixture.channel();
    let Event::Ask { conn, .. } = fixture.next_event() else {
        panic!("no ask")
    };
    phone.write_all(&[0x82, 0x01, 0x07]).unwrap();
    assert!(matches!(fixture.next_event(), Event::ChannelBroken { conn: c } if c == conn));
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn: c } if c == conn));
}

// Row C2: the phone leaving is reported.
// BREAK: a phone that drops the connection is never reported gone.
#[test]
fn a_phone_that_leaves_is_reported_gone() {
    let fixture = open(vec![loopback()]);
    let phone = fixture.channel();
    let Event::Ask { conn, .. } = fixture.next_event() else {
        panic!("no ask")
    };
    drop(phone);
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn: c } if c == conn));
}

// "Numbers": connections served at once.
// BREAK: the limit on open connections is not enforced.
#[test]
fn connections_over_the_limit_are_turned_away() {
    let fixture = open(vec![loopback()]);
    let held: Vec<_> = (0..CONNECTIONS_MAX).map(|_| fixture.tcp()).collect();
    std::thread::sleep(Duration::from_millis(300));
    let mut extra = fixture.tcp();
    assert_eq!(read_to_close(&mut extra), "");
    let event = fixture.next_event();
    let why = TurnedAway::TooManyConnections;
    assert!(
        matches!(event, Event::TurnedAway { why: w, .. } if w == why),
        "{event:?}"
    );
    drop(held);
}
