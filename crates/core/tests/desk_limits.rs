//! Design 01: what the desk decides. Rows E, F and G: what gets through.

mod common;

use std::time::Duration;

use common::*;
use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::record::{Ending, Line};
use sss_core::signal::{Action, Event, Moment};
use sss_core::tuning::INPUTS_PER_SECOND;

// Rows E3, E4: a message of any other shape ends the session.
// BREAK: a bad message is ignored and the session carries on.
#[test]
fn a_message_of_the_wrong_shape_ends_the_session() {
    for bad in [vec![1, 0, 0, 0], vec![9, 0, 0, 0, 0], vec![1, 0x27, 0x11, 0, 0], vec![]] {
        let (mut desk, _) = live();
        let actions = desk.handle(Event::FromPhone { conn: PHONE, bytes: bad.clone() }, at(1));
        assert_eq!(ended(&actions), Some(Ending::BadMessage), "{bad:?}");
        assert!(!actions.iter().any(|a| matches!(a, Action::Apply(_))));
    }
}

// Row E5: 120 inputs in one second pass; the next is dropped, not queued;
// a second later they pass again. The dropped one is counted.
// BREAK: the limit is not enforced, or the count never resets.
#[test]
fn inputs_over_the_limit_are_dropped_not_queued() {
    assert_eq!(INPUTS_PER_SECOND, 120);
    let (mut desk, _) = live();
    let send = |desk: &mut Desk, millis: u64| {
        let now = Moment(Duration::from_millis(millis));
        desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, now).len()
    };
    for n in 0..INPUTS_PER_SECOND {
        assert_eq!(send(&mut desk, 1_000), 1, "input {n}");
    }
    assert_eq!(send(&mut desk, 1_999), 0);
    assert_eq!(send(&mut desk, 2_000), 1);
    let actions = desk.handle(Event::Typed(Word::Stop), at(3));
    let dropped = |a: &Action| matches!(a, Action::Record(Line::Ended { dropped_inputs: 1, .. }));
    assert!(actions.iter().any(dropped), "{actions:?}");
}

// Row F3: a picture goes only to the one live session's phone.
// BREAK: a picture is sent for the wrong session, or to the wrong phone.
#[test]
fn a_picture_goes_only_to_the_live_session() {
    let (mut desk, session) = live();
    let actions = desk.handle(Event::Picture { session, jpeg: jpeg() }, at(1));
    assert_eq!(statuses(&actions), [(PHONE, vec![1, 0xFF, 0xD8, 7, 7])]);
    let [Action::Tell { message, .. }] = actions.as_slice() else {
        panic!("expected one message, got {actions:?}");
    };
    assert!(message.is_picture());
    let (_, another) = live();
    let (mut desk, _) = live();
    desk.handle(Event::Typed(Word::Stop), at(1));
    desk.handle(Event::Ask { conn: OTHER, peer: peer(77) }, at(2));
    let newer = session_of(&desk.handle(Event::Typed(Word::Allow), at(2)));
    desk.handle(Event::DesktopOpened { session: newer }, at(2));
    assert_ne!(another, newer);
    assert_eq!(desk.handle(Event::Picture { session: another, jpeg: jpeg() }, at(3)), []);
}

// Row G3: what the network shell reports goes on the record.
// BREAK: refusals at the door are not recorded.
#[test]
fn what_happens_at_the_door_is_recorded() {
    use sss_core::peer::TurnedAway;
    use sss_core::request::Bad;
    let mut desk = Desk::new();
    let addr = "8.8.8.8".parse().unwrap();
    let why = TurnedAway::NotPrivate;
    assert_eq!(
        desk.handle(Event::TurnedAway { addr, why }, at(0)),
        [Action::Record(Line::TurnedAway { addr, why })]
    );
    let (peer, why) = (peer(198), Bad::Target);
    assert_eq!(
        desk.handle(Event::BadRequest { peer, why }, at(0)),
        [Action::Record(Line::BadRequest { peer, why })]
    );
    assert_eq!(
        desk.handle(Event::PageServed { peer }, at(0)),
        [Action::Record(Line::PageServed { peer })]
    );
}
