//! Design 01 at the door: rows A2, E1, E2 and the channel, over real HTTPS
//! on the loopback address.

mod common;

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

use common::{loopback, open, open_with};
use sss_core::channel::base64;
use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::peer::{Net, TurnedAway};
use sss_core::phrase::Phrase;
use sss_core::request::Bad;
use sss_core::signal::{Action, Event, Moment};
use sss_core::tuning::{CONNECTIONS_PER_ADDRESS, HEAD_MAX, HEAD_WAIT, PHONE_SILENCE_MAX};
use sss_shell_net::Door;
use sss_shell_net::random_numbers;
use sss_test_phone::{
    ask, channel_at, channel_request, page_request, read_any_frame, read_frame, read_to_close,
    send_message,
};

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
    let script = body.split_once("<script>").unwrap().1.split_once("</script>").unwrap().0;
    assert!(script.contains("new WebSocket"));
    let sum = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, script.as_bytes());
    assert!(head.contains(&format!("script-src 'sha256-{}'", base64(sum.as_ref()))), "{head}");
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
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::Target, .. }));
    let answer = fixture.ask("GET / HTTP/1.1\r\nHost: evil.example\r\n\r\n");
    assert!(answer.starts_with("HTTP/1.1 400 "), "{answer}");
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::Host, .. }));
}

// Row E2: a head that never ends is cut off at its limit.
// BREAK: the door keeps reading a head past its limit.
#[test]
fn an_endless_head_is_cut_off() {
    let fixture = open(vec![loopback()]);
    let mut phone = fixture.phone();
    let endless = format!("GET / HTTP/1.1\r\nX: {}", "a".repeat(HEAD_MAX + 4096));
    let _ = phone.write_all(endless.as_bytes());
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::TooLong, .. }));
    assert!(read_to_close(&mut phone).starts_with("HTTP/1.1 400 "));
}

// Row E2, "Numbers": a phone that sends nothing more is refused once
// HEAD_WAIT is up, and the refusal is reported.
// BREAK: a silent connection is held open for ever.
#[test]
fn a_silent_connection_is_let_go() {
    let fixture = open(vec![loopback()]);
    let mut phone = fixture.phone();
    phone.write_all(b"GET / HTTP/1.1\r\n").unwrap();
    let began = Instant::now();
    assert!(read_to_close(&mut phone).starts_with("HTTP/1.1 400 "));
    let took = began.elapsed();
    assert!(took >= HEAD_WAIT - Duration::from_millis(200), "closed after only {took:?}");
    assert!(took < HEAD_WAIT + Duration::from_secs(2), "closed only after {took:?}");
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::TooSlow, .. }));
}

// Row E8: the one wait covers the whole of a request's start. A
// connection that sends nothing at all, or its first byte only after 4
// seconds, is let go when the 5 seconds are up, not 5 seconds after that.
// BREAK: the wait starts afresh once the first byte has come.
#[test]
fn a_connection_slow_to_start_gets_no_second_wait() {
    let fixture = open(vec![loopback()]);
    let mut silent = fixture.tcp();
    let mut late = fixture.tcp();
    let began = Instant::now();
    std::thread::sleep(Duration::from_secs(4));
    late.write_all(&[0x16]).unwrap();
    for stream in [&mut silent, &mut late] {
        let _ = read_to_close(stream);
        let took = began.elapsed();
        assert!(took >= HEAD_WAIT - Duration::from_millis(200), "closed after only {took:?}");
        assert!(took < HEAD_WAIT + Duration::from_secs(2), "held for {took:?}");
    }
    for _ in 0..2 {
        assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::TooSlow, .. }));
    }
}

// Row E2, "Numbers": a phone that drips its request a byte at a time gets
// no longer than one that sends nothing.
// BREAK: the wait starts again with every byte that arrives.
#[test]
fn a_dripped_request_gets_no_extra_time() {
    let fixture = open(vec![loopback()]);
    let mut phone = fixture.phone();
    let began = Instant::now();
    while began.elapsed() < HEAD_WAIT + Duration::from_secs(3) {
        if phone.write_all(b"a").and_then(|()| phone.flush()).is_err() {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::TooSlow, .. }));
    let took = began.elapsed();
    assert!(took < HEAD_WAIT + Duration::from_secs(2), "held for {took:?}");
}

// Row E9: a request in plain HTTP gets a pointer to the same address over
// HTTPS "and nothing else": the whole answer is fixed, built from the
// door's own address and from nothing the request said, whatever the
// request's first byte. Row G4: it is reported.
// BREAK: plain HTTP is answered with something a browser cannot read, or
// with anything more than the pointer.
#[test]
fn a_request_without_https_is_pointed_to_https() {
    let fixture = open(vec![loopback()]);
    let wanted = format!(
        "HTTP/1.1 307 Temporary Redirect\r\nLocation: https://{}/\r\n\
         Cache-Control: no-store\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
        fixture.door.host()
    );
    let requests: [&[u8]; 4] = [
        b"GET /x HTTP/1.1\r\nHost: evil.example\r\n\r\n",
        b"POST / HTTP/1.1\r\n\r\n",
        &[0],
        &[0x17, 3],
    ];
    for request in requests {
        let mut stream = fixture.tcp();
        let _ = stream.write_all(request);
        assert_eq!(read_to_close(&mut stream), wanted, "for {request:?}");
        assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::NotHttps, .. }));
    }
}

// Row G4: HTTPS that breaks off is reported.
// BREAK: a connection that starts as HTTPS and sends rubbish leaves no trace.
#[test]
fn broken_https_is_reported() {
    let fixture = open(vec![loopback()]);
    let mut stream = fixture.tcp();
    let _ = stream.write_all(&[0x16, 0x03, 0x01, 0xFF, 0xFF, 0x00, 0x00, 0x00]);
    assert!(!read_to_close(&mut stream).contains("HTTP/1.1"));
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::Unreadable, .. }));
}

// Row E1 and the channel: asking, a status out, an input in, hanging up.
// BREAK: a message to the phone is lost when the door hangs up right after it.
#[test]
fn the_channel_carries_messages_both_ways_and_ends_cleanly() {
    let fixture = open(vec![loopback()]);
    let mut desk = Desk::new();
    let mut phone = fixture.channel();
    let Event::Ask { conn, peer } = fixture.next_event() else { panic!("no ask") };
    assert_eq!(peer.addr(), LOCAL);
    decide(&mut desk, &fixture.door, Event::Ask { conn, peer });
    assert_eq!(read_frame(&mut phone), (2, vec![2, 1]));
    send_message(&mut phone, &[1, 0, 0, 0, 0]);
    let Event::FromPhone { conn: from, bytes } = fixture.next_event() else { panic!("no input") };
    assert_eq!((from, bytes), (conn, vec![1, 0, 0, 0, 0]));
    // Hang up a moment after the door last looked at this phone's mailbox,
    // so the last message and the hanging up arrive between two looks.
    std::thread::sleep(Duration::from_millis(20));
    decide(&mut desk, &fixture.door, Event::Typed(Word::Deny));
    assert_eq!(read_frame(&mut phone), (2, vec![2, 10]));
    assert_eq!(read_frame(&mut phone), (8, vec![0x03, 0xE8]));
    let mut after = Vec::new();
    let _ = phone.read_to_end(&mut after);
    assert_eq!(after, []);
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn: c } if c == conn));
}

// Row E3 at the door: a frame of the wrong shape breaks the channel, and
// the phone is still told why before the door closes.
// BREAK: a broken frame is skipped, or the phone is cut off without a word.
#[test]
fn a_frame_of_the_wrong_shape_breaks_the_channel() {
    let fixture = open(vec![loopback()]);
    let mut desk = Desk::new();
    let mut phone = fixture.channel();
    let Event::Ask { conn, peer } = fixture.next_event() else { panic!("no ask") };
    decide(&mut desk, &fixture.door, Event::Ask { conn, peer });
    assert_eq!(read_frame(&mut phone), (2, vec![2, 1]));
    phone.write_all(&[0x82, 0x01, 0x07]).unwrap();
    assert!(matches!(fixture.next_event(), Event::ChannelBroken { conn: c } if c == conn));
    decide(&mut desk, &fixture.door, Event::ChannelBroken { conn });
    assert_eq!(read_frame(&mut phone), (2, vec![2, 16]));
    assert_eq!(read_frame(&mut phone), (8, vec![0x03, 0xE8]));
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn: c } if c == conn));
}

// Row C2: the phone leaving is reported.
// BREAK: a phone that drops the connection is never reported gone.
#[test]
fn a_phone_that_leaves_is_reported_gone() {
    let fixture = open(vec![loopback()]);
    let phone = fixture.channel();
    let Event::Ask { conn, .. } = fixture.next_event() else { panic!("no ask") };
    drop(phone);
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn: c } if c == conn));
}

// Row C2 and "Numbers": a phone that goes without a word (its Wi-Fi gone)
// sends nothing, not even a goodbye. It is asked whether it is there, and
// counted gone after 6 seconds of silence; a phone that answers stays.
// BREAK: a phone that has silently gone is held for ever.
#[test]
fn a_phone_gone_without_a_word_is_counted_gone_and_one_that_answers_stays() {
    let fixture = open(vec![loopback()]);
    let mut answering = fixture.channel();
    let Event::Ask { conn: stays, .. } = fixture.next_event() else { panic!("no ask") };
    let mut silent = fixture.channel();
    let Event::Ask { conn: goes, .. } = fixture.next_event() else { panic!("no ask") };
    let began = Instant::now();
    // The answering phone reads, and so answers each ping, until the
    // door closes on it at the end of the test.
    let reading = std::thread::spawn(move || while let (2, _) = read_frame(&mut answering) {});
    assert_eq!(read_any_frame(&mut silent), (9, vec![]), "the door did not ask");
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn } if conn == goes));
    let took = began.elapsed();
    assert!(took >= PHONE_SILENCE_MAX, "counted gone after only {took:?}");
    assert!(took < PHONE_SILENCE_MAX + Duration::from_secs(2), "took {took:?}");
    // The answering phone has been here longer than the silent one was,
    // and is still here.
    fixture.no_event_for(Duration::from_millis(500));
    fixture.door.hang_up(stays);
    assert!(matches!(fixture.next_event(), Event::PhoneGone { conn } if conn == stays));
    reading.join().unwrap();
}

// "Numbers": one address may hold 3 connections. The fourth is turned
// away; once the others are let go, the address is served again.
// BREAK: the limit is not enforced, or a place is never given back.
#[test]
fn connections_over_the_limit_are_turned_away_until_a_place_is_free() {
    let fixture = open(vec![loopback()]);
    let held: Vec<_> = (0..CONNECTIONS_PER_ADDRESS).map(|_| fixture.tcp()).collect();
    std::thread::sleep(Duration::from_millis(300));
    let mut extra = fixture.tcp();
    assert_eq!(read_to_close(&mut extra), "");
    let event = fixture.next_event();
    let why = TurnedAway::TooManyFromThisAddress;
    assert!(matches!(event, Event::TurnedAway { why: w, .. } if w == why), "{event:?}");
    drop(held);
    for _ in 0..CONNECTIONS_PER_ADDRESS {
        assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::Unreadable, .. }));
    }
    assert!(fixture.ask(&fixture.page_request()).starts_with("HTTP/1.1 200 OK"));
}

// Design 05, rows O3 to O5: in open mode a request without the right
// passphrase is given no answer at all, over HTTPS or not, whatever it
// asks for; it is still reported. With the passphrase, the page and the
// channel are given as ever.
// BREAK: something is said to a phone that did not give the passphrase.
#[test]
fn in_open_mode_nothing_is_said_without_the_passphrase() {
    let phrase = Phrase::from_numbers([1, 2, 3, 4, 5, 6]);
    let (words, wrong) = (phrase.words().to_owned(), Phrase::from_numbers([1, 2, 3, 4, 5, 7]));
    let fixture = open_with(vec![loopback()], Some(phrase));
    let host = fixture.door.host().to_owned();
    let silent = [
        page_request(&host),
        format!("GET /{} HTTP/1.1\r\nHost: {host}\r\n\r\n", wrong.words()),
        format!("GET /{words}x HTTP/1.1\r\nHost: {host}\r\n\r\n"),
        format!("GET /{} HTTP/1.1\r\nHost: {host}\r\n\r\n", words.replacen('a', "b", 1)),
        format!("POST /{words} HTTP/1.1\r\nHost: {host}\r\n\r\n"),
        channel_request(&host, "/channel"),
        channel_request(&host, &format!("/{}/channel", wrong.words())),
        "rubbish\r\n\r\n".to_owned(),
    ];
    for request in silent {
        assert_eq!(ask(&host, &fixture.certificate, &request), "", "for {request:?}");
        let event = fixture.next_event();
        assert!(matches!(event, Event::BadRequest { why: Bad::NoPhrase, .. }), "{event:?}");
    }
    let mut plain = fixture.tcp();
    plain.write_all(b"GET / HTTP/1.1\r\n\r\n").unwrap();
    assert_eq!(read_to_close(&mut plain), "");
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::NotHttps, .. }));
    // A head too long to be read to its end is told nothing either,
    // whatever it starts with: it never got as far as showing the
    // passphrase to be looked at.
    for start in [format!("GET /{words} HTTP/1.1"), "GET / HTTP/1.1".to_owned()] {
        let endless = format!("{start}\r\nX: {}", "a".repeat(2 * HEAD_MAX));
        assert_eq!(ask(&host, &fixture.certificate, &endless), "", "for {start}");
        assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::TooLong, .. }));
    }
    // With the passphrase: the page, and the channel; and a request that
    // has it but is wrong otherwise is answered as any wrong request is.
    let page = format!("GET /{words} HTTP/1.1\r\nHost: {host}\r\n\r\n");
    assert!(ask(&host, &fixture.certificate, &page).starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(matches!(fixture.next_event(), Event::PageServed { .. }));
    let elsewhere = format!("GET /{words} HTTP/1.1\r\nHost: evil.example\r\n\r\n");
    assert!(ask(&host, &fixture.certificate, &elsewhere).starts_with("HTTP/1.1 400 "));
    assert!(matches!(fixture.next_event(), Event::BadRequest { why: Bad::Host, .. }));
    let _phone = channel_at(&host, &fixture.certificate, &format!("/{words}/channel"));
    assert!(matches!(fixture.next_event(), Event::Ask { .. }));
}

// Design 05, row O2: the numbers a passphrase is drawn from come from the
// system's randomness: they differ from one asking to the next, and every
// one of the sixteen bits of a number is sometimes set and sometimes not,
// so that all 2,048 words can be drawn.
// BREAK: the passphrase is the same at every start, or drawn from few words.
#[test]
fn the_numbers_for_a_passphrase_are_random() {
    let draws: Vec<[u16; 6]> = (0..200).map(|_| random_numbers().unwrap()).collect();
    let all: Vec<u16> = draws.iter().flatten().copied().collect();
    let (ever_set, ever_unset) =
        all.iter().fold((0u16, 0u16), |(set, unset), n| (set | n, unset | !n));
    assert_eq!((ever_set, ever_unset), (u16::MAX, u16::MAX));
    let mut distinct = draws.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), draws.len(), "two draws of six numbers were the same");
}
