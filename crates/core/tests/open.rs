//! Design 05: open mode.

mod common;

use common::*;
use sss_core::arguments::{self, Asked};
use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::phrase::{PHRASE_WORDS, Phrase};
use sss_core::record::Line;
use sss_core::request::{Bad, Request, https_redirect, read, refusal, refusal_unread};
use sss_core::signal::{Action, Event, Shown, Stage};

const HOST: &str = "192.168.20.180:8443";

fn phrase() -> Phrase {
    Phrase::from_numbers([0, 1, 2047, 3, 2, 1])
}

// Row O2: six words, each picked by one number from a list of 2,048, so
// every word is as likely as every other. The list starts abandon,
// ability, able, about and ends with zoo; a number past the list's end
// wraps round evenly, 2,048 picking the first word again.
// BREAK: the words are not picked evenly, or there are fewer than six.
#[test]
fn a_passphrase_is_six_words_each_picked_by_one_number() {
    assert_eq!(PHRASE_WORDS, 6);
    assert_eq!(phrase().words(), "abandon-ability-zoo-about-able-ability");
    let wrapped = Phrase::from_numbers([2048, 2049, 4095, 65535, 65534, 0]);
    assert_eq!(wrapped.words(), "abandon-ability-zoo-zoo-zone-abandon");
    assert_eq!(include_str!("../src/words.txt").lines().count(), 2048);
}

// Row O2: the passphrase is never printed by accident.
// BREAK: a passphrase shows up wherever one is printed for finding faults.
#[test]
fn a_passphrase_is_not_printed_by_accident() {
    assert_eq!(format!("{:?}", phrase()), "Phrase(hidden)");
    assert_eq!(format!("{:?}", Some(phrase())), "Some(Phrase(hidden))");
}

// Row O3: only the whole passphrase, exactly, is the passphrase.
// BREAK: a part of the passphrase, or one with more after it, is taken.
#[test]
fn only_the_whole_passphrase_is_the_passphrase() {
    let right = phrase();
    assert!(right.is(b"abandon-ability-zoo-about-able-ability"));
    assert!(!right.is(b"abandon-ability-zoo-about-able-abilitz"));
    assert!(!right.is(b"bbandon-ability-zoo-about-able-ability"));
    assert!(!right.is(b"abandon-ability-zoo-about-able-abilit"));
    assert!(!right.is(b"abandon-ability-zoo-about-able-abilityy"));
    assert!(!right.is(b"ABANDON-ABILITY-ZOO-ABOUT-ABLE-ABILITY"));
    assert!(!right.is(b""));
}

fn head(line: &str) -> Vec<u8> {
    format!("{line}\r\nHost: {HOST}\r\n\r\n").into_bytes()
}

// Rows O3 to O5: in open mode the page is at the passphrase and the
// channel under it, and nowhere else; with the passphrase a request is
// read as strictly as ever; without open mode the passphrase is no path.
// BREAK: the page or the channel can be had without the passphrase.
#[test]
fn in_open_mode_every_request_carries_the_passphrase() {
    let (right, words) = (phrase(), "abandon-ability-zoo-about-able-ability");
    let open = |line: &str| read(&head(line), HOST, Some(&right));
    assert_eq!(open(&format!("GET /{words} HTTP/1.1")), Ok(Request::Page));
    assert_eq!(open(&format!("GET /{words}/channel HTTP/1.1")), Err(Bad::NotAnUpgrade));
    for without in ["GET / HTTP/1.1", "GET /channel HTTP/1.1", "GET /abandon HTTP/1.1"] {
        assert_eq!(open(without), Err(Bad::NoPhrase), "{without}");
    }
    // A wrong passphrase as long as the right one, one letter out.
    let near = "abandon-ability-zoo-about-able-abilitz";
    assert_eq!(open(&format!("GET /{near} HTTP/1.1")), Err(Bad::NoPhrase));
    assert_eq!(open(&format!("GET /{near}/channel HTTP/1.1")), Err(Bad::NoPhrase));
    assert_eq!(open(&format!("GET /{words}x HTTP/1.1")), Err(Bad::NoPhrase));
    assert_eq!(open(&format!("GET /{words}")), Err(Bad::NoPhrase));
    assert_eq!(open(&format!("GET //{words} HTTP/1.1")), Err(Bad::NoPhrase));
    assert_eq!(open(&format!("get /{words} HTTP/1.1")), Err(Bad::NoPhrase));
    assert_eq!(open(&format!("POST /{words} HTTP/1.1")), Err(Bad::NoPhrase));
    // With the passphrase, the rest is read as ever.
    assert_eq!(open(&format!("GET /{words}/other HTTP/1.1")), Err(Bad::Target));
    assert_eq!(open(&format!("GET /{words}//channel HTTP/1.1")), Err(Bad::Target));
    assert_eq!(open(&format!("GET /{words} HTTP/1.0")), Err(Bad::Version));
    let elsewhere = format!("GET /{words} HTTP/1.1\r\nHost: evil.example\r\n\r\n");
    assert_eq!(read(elsewhere.as_bytes(), HOST, Some(&right)), Err(Bad::Host));
    // Not in open mode, the passphrase is just a path that is not there.
    assert_eq!(read(&head(&format!("GET /{words} HTTP/1.1")), HOST, None), Err(Bad::Target));
}

// Row O3: the passphrase is looked for before anything else is read. A
// request without it is refused for that, whatever else is wrong with
// it: too long, not text, no end.
// BREAK: a request without the passphrase is read further, and answered.
#[test]
fn the_passphrase_is_looked_for_first() {
    let right = phrase();
    let long = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(20_000));
    for wrong in [long.as_bytes(), b"GET /\0\0 HTTP/1.1\r\n\r\n", b"", b"GET /", b"\xff\xfe"] {
        assert_eq!(read(wrong, HOST, Some(&right)), Err(Bad::NoPhrase));
    }
}

// Row O4: a request without the passphrase is given no answer, and in
// open mode plain HTTP is given none either; other refusals, and plain
// HTTP outside open mode, are answered as before.
// BREAK: a phone without the passphrase is told something.
#[test]
fn nothing_is_answered_without_the_passphrase() {
    assert_eq!(refusal(Bad::NoPhrase), None);
    assert!(refusal(Bad::Host).is_some());
    // A request that could not even be read whole has shown no
    // passphrase: in open mode it is told nothing either.
    for unread in [Bad::TooLong, Bad::TooSlow, Bad::Unreadable] {
        assert_eq!(refusal_unread(unread, true), None);
        assert_eq!(refusal_unread(unread, false), refusal(unread));
        assert!(refusal(unread).is_some());
    }
    assert_eq!(https_redirect(HOST, true), None);
    let redirect = String::from_utf8(https_redirect(HOST, false).unwrap()).unwrap();
    assert!(redirect.starts_with("HTTP/1.1 307 "), "{redirect}");
}

// Row O6: at an open desk, a phone that asks is approved at once, with
// nobody typing `allow`, and the record says it was by its passphrase.
// The person at the computer is not asked. `stop` still ends the session;
// a second phone is still told the desk is busy.
// BREAK: open mode waits for `allow`, or an ordinary desk does not.
#[test]
fn at_an_open_desk_a_phone_is_approved_at_once() {
    let mut desk = Desk::for_open_mode(0);
    let asked = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
    assert_eq!(statuses(&asked), [(PHONE, vec![2, 1]), (PHONE, vec![2, 2])]);
    let allowed = Line::Allowed { peer: peer(198), by_phrase: true };
    assert!(asked.contains(&Action::Record(allowed)), "{asked:?}");
    assert!(!asked.iter().any(|action| matches!(action, Action::Show(Shown::Question(_)))));
    let let_in = Shown::Stage { peer: peer(198), stage: Stage::LetIn };
    assert!(asked.contains(&Action::Show(let_in)), "{asked:?}");
    assert_eq!(desk.handle(Event::Typed(Word::Unknown), at(1)), [Action::Show(Shown::OpenWords)]);
    let session = session_of(&asked);
    let live = desk.handle(Event::DesktopOpened { session }, at(1));
    assert_eq!(statuses(&live), [(PHONE, vec![2, 3])]);
    let busy = desk.handle(Event::Ask { conn: OTHER, peer: peer(77) }, at(2));
    assert_eq!(statuses(&busy), [(OTHER, vec![2, 15])]);
    assert_eq!(desk.handle(Event::Typed(allow(&desk)), at(2)), [Action::Show(Shown::OpenWords)]);
    let stopped = desk.handle(Event::Typed(Word::Stop), at(3));
    assert_eq!(statuses(&stopped), [(PHONE, vec![2, 12])]);
    // An ordinary desk still asks the person at the computer.
    let ordinary = Desk::new(0).handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
    assert_eq!(statuses(&ordinary), [(PHONE, vec![2, 1])]);
    assert!(ordinary.contains(&Action::Show(Shown::Question(peer(198)))));
}

// Row O1: open mode is asked for by `--open`, once, and by nothing else.
// BREAK: the program is in open mode without being asked, or not when asked.
#[test]
fn open_mode_is_asked_for_on_the_command_line() {
    let run = |practice, open| Ok(Asked::Run { practice, open, network: None, port: 8443 });
    assert_eq!(arguments::read(&["--open"]), run(false, true));
    assert_eq!(arguments::read(&["--practice", "--open"]), run(true, true));
    assert_eq!(arguments::read(&["--practice"]), run(true, false));
    assert_eq!(arguments::read(&[]), run(false, false));
    assert!(arguments::read(&["--open", "--open"]).unwrap_err().0.contains("twice"));
    assert!(arguments::read(&["--open=yes"]).is_err());
    assert!(arguments::help().contains("--open"));
}

// Rows O2 and O6: the record says that the program listens in open mode
// and that a phone was let in by its passphrase; it has no passphrase.
// BREAK: the record does not tell open mode from the ordinary one.
#[test]
fn the_record_says_open_mode_and_never_the_passphrase() {
    let listening = Line::Listening { host: HOST.into(), open: true }.to_string();
    assert_eq!(
        listening,
        "LISTENING on https://192.168.20.180:8443 in OPEN MODE: a passphrase lets a phone in"
    );
    let ordinary = Line::Listening { host: HOST.into(), open: false }.to_string();
    assert_eq!(ordinary, "LISTENING on https://192.168.20.180:8443");
    let by_phrase = Line::Allowed { peer: peer(198), by_phrase: true }.to_string();
    assert_eq!(by_phrase, "ALLOWED 192.168.20.198 (open mode: by its passphrase)");
    let by_hand = Line::Allowed { peer: peer(198), by_phrase: false }.to_string();
    assert_eq!(by_hand, "ALLOWED 192.168.20.198");
}

// R17: in open mode `stop` shuts the door as well. Whoever has the
// passphrase could otherwise be back the next moment. A phone that asks
// while it is shut is told the session was stopped and is hung up on,
// with nothing asked of the desktop; `open` lets phones in again. At an
// ordinary desk `stop` shuts nothing and `open` is no word at all.
// BREAK: after `stop` in open mode the phone simply connects again.
#[test]
fn stop_in_open_mode_keeps_phones_out_until_open_is_typed() {
    let mut desk = Desk::for_open_mode(0);
    desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
    let stopped = desk.handle(Event::Typed(Word::Stop), at(2));
    assert_eq!(statuses(&stopped), [(PHONE, vec![2, 12])]);
    // The record says when the door was shut, and when it was opened.
    let shut = [Action::Record(Line::DoorShut), Action::Show(Shown::Shut)];
    assert_eq!(stopped[stopped.len() - 2..], shut);
    let back = desk.handle(Event::Ask { conn: OTHER, peer: peer(198) }, at(3));
    assert_eq!(back[0], Action::Record(Line::Shut { peer: peer(198) }));
    assert_eq!(statuses(&back), [(OTHER, vec![2, 12])]);
    assert_eq!(back[2], Action::HangUp { conn: OTHER });
    assert!(!back.iter().any(|action| matches!(action, Action::OpenDesktop { .. })));
    assert_eq!(Line::Shut { peer: peer(198) }.to_string().split(' ').next(), Some("SHUT"));
    // With nobody connected `stop` shuts it too.
    assert_eq!(desk.handle(Event::Typed(Word::Stop), at(4)), shut);
    let opened = [Action::Record(Line::DoorOpened), Action::Show(Shown::Reopened)];
    assert_eq!(desk.handle(Event::Typed(Word::Open), at(5)), opened);
    assert!(Line::DoorShut.to_string().starts_with("DOOR SHUT"));
    assert!(Line::DoorOpened.to_string().starts_with("DOOR OPENED"));
    let again = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(6));
    assert!(again.iter().any(|action| matches!(action, Action::OpenDesktop { .. })));
    // Open already: `open` is then only one of the words.
    assert_eq!(desk.handle(Event::Typed(Word::Open), at(7)), [Action::Show(Shown::OpenWords)]);
    let mut ordinary = asked();
    ordinary.handle(Event::Typed(Word::Stop), at(1));
    assert_eq!(ordinary.handle(Event::Typed(Word::Open), at(2)), [Action::Show(Shown::Words)]);
    let asks = ordinary.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(3));
    assert!(asks.contains(&Action::Show(Shown::Question(peer(198)))));
}
