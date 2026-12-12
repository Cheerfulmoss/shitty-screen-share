//! Design 01: what the desk decides. Rows E, F and G: what gets through.

mod common;

use std::time::Duration;

use common::*;
use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::frame::{Jpeg, Part};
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
// once a second has gone by since the first, they pass again.
// BREAK: the limit is not enforced.
#[test]
fn inputs_over_the_limit_are_dropped_not_queued() {
    assert_eq!(INPUTS_PER_SECOND, 120);
    let (mut desk, _) = live();
    for n in 0..INPUTS_PER_SECOND {
        assert_eq!(send(&mut desk, 1_000), 1, "input {n}");
    }
    assert_eq!(send(&mut desk, 1_999), 0);
    assert_eq!(send(&mut desk, 2_000), 1);
    let actions = desk.handle(Event::Typed(Word::Stop), at(3));
    let dropped = |a: &Action| matches!(a, Action::Record(Line::Ended { dropped_inputs: 1, .. }));
    assert!(actions.iter().any(dropped), "{actions:?}");
}

// Row E5: the limit holds in ANY one second, not only in seconds counted
// from the first input. One input at 0 ms and 119 at 930 ms fill the second
// that ends at 1000 ms. At 1050 ms the second that ends there still holds
// the 119, so only 1 more passes and 119 are dropped.
// BREAK: the count starts afresh at fixed one-second marks.
#[test]
fn the_input_limit_holds_across_any_one_second() {
    let (mut desk, _) = live();
    assert_eq!(send(&mut desk, 0), 1);
    let passed_at_930: usize = (0..119).map(|_| send(&mut desk, 930)).sum();
    assert_eq!(passed_at_930, 119);
    let passed_at_1050: usize = (0..120).map(|_| send(&mut desk, 1_050)).sum();
    assert_eq!(passed_at_1050, 1);
}

// Row E5: only moves are rationed. With the second already full of moves,
// a press and a release still pass: a dropped release would leave the
// button held down on the computer.
// BREAK: presses and releases are dropped by the limit like moves.
#[test]
fn a_press_or_release_is_never_dropped_by_the_limit() {
    let (mut desk, _) = live();
    let passed: usize = (0..200).map(|_| send(&mut desk, 500)).sum();
    assert_eq!(passed, 120);
    let now = Moment(Duration::from_millis(600));
    for kind in [2, 3] {
        let bytes = vec![kind, 0x13, 0x88, 0x09, 0xC4];
        let actions = desk.handle(Event::FromPhone { conn: PHONE, bytes }, now);
        assert!(matches!(actions.as_slice(), [Action::Apply(_)]), "kind {kind}: {actions:?}");
    }
    assert_eq!(send(&mut desk, 600), 0, "a move is still over the limit");
}

fn send(desk: &mut Desk, millis: u64) -> usize {
    let now = Moment(Duration::from_millis(millis));
    desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, now).len()
}

// Row F3: a picture goes only to the one live session's phone.
// BREAK: a picture is sent for the wrong session, or to the wrong phone.
#[test]
fn a_picture_goes_only_to_the_live_session() {
    let (mut desk, session) = live();
    let actions = desk.handle(Event::Picture { session, jpeg: jpeg() }, at(1));
    // Row V3: the kind, the part's four edges (here the whole screen: 0, 0,
    // 10000, 10000), then the picture.
    let whole = vec![1, 0, 0, 0, 0, 0x27, 0x10, 0x27, 0x10, 0xFF, 0xD8, 7, 7];
    assert_eq!(statuses(&actions), [(PHONE, whole)]);
    let part = Part::new(2500, 0, 7500, 10_000).unwrap();
    let of_part = Jpeg::of(part, vec![0xFF, 0xD8, 8]).unwrap();
    let actions = desk.handle(Event::Picture { session, jpeg: of_part }, at(1));
    let middle = vec![1, 0x09, 0xC4, 0, 0, 0x1D, 0x4C, 0x27, 0x10, 0xFF, 0xD8, 8];
    assert_eq!(statuses(&actions), [(PHONE, middle)]);
    let [Action::Tell { message, .. }] = actions.as_slice() else {
        panic!("expected one message, got {actions:?}");
    };
    assert!(message.is_picture());
    let (_, another) = live();
    let (mut desk, _) = live();
    desk.handle(Event::Typed(Word::Stop), at(1));
    desk.handle(Event::Ask { conn: OTHER, peer: peer(77) }, at(2));
    let newer = session_of(&desk.handle(Event::Typed(allow(&desk)), at(2)));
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
    let mut desk = Desk::new(0);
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

// Row G3 with "Numbers": a device that knocks over and over cannot fill the
// record, and cannot push a real session's lines out of it. 100 refusals in
// one minute leave 60 lines; the session that follows is recorded in full.
// BREAK: refusals are not rationed, or the ration swallows a session's lines.
#[test]
fn noise_at_the_door_is_rationed_but_a_session_is_always_recorded() {
    use sss_core::peer::TurnedAway;
    let mut desk = Desk::new(0);
    let knock =
        || Event::TurnedAway { addr: "8.8.8.8".parse().unwrap(), why: TurnedAway::NotPrivate };
    let written: usize = (0..100).map(|_| desk.handle(knock(), at(1)).len()).sum();
    assert_eq!(written, 60);
    // Asking is noise too, and this minute's share is used up.
    let asked = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(2));
    assert!(!asked.iter().any(|a| matches!(a, Action::Record(_))), "{asked:?}");
    let allowed = desk.handle(Event::Typed(allow(&desk)), at(3));
    assert!(allowed.contains(&Action::Record(Line::Allowed { peer: peer(198), by_phrase: false })));
    let session = session_of(&allowed);
    let went_live = desk.handle(Event::DesktopOpened { session }, at(4));
    assert!(went_live.contains(&Action::Record(Line::Live { peer: peer(198) })));
    let stopped = desk.handle(Event::Typed(Word::Stop), at(5));
    assert_eq!(ended(&stopped), Some(Ending::StoppedOnComputer));
    // The next minute opens with the count of what was left out: 40 knocks
    // and the one request.
    let next_minute = desk.handle(Event::Tick, at(61));
    assert_eq!(next_minute, [Action::Record(Line::HeldBack { count: 41 })]);
}

// Row G3 with "Numbers", and R17: a device that asks and leaves, over and
// over, is taken in only twelve times a minute. Each asking is dealt four
// figures, and one that could ask without end would soon be dealt the
// figures another phone is showing. Past twelve it is turned away with a
// word of its own, dealt nothing, and shown nowhere; the record takes its
// ration of lines and counts the rest, and says that count before it
// stops. The next minute a phone can ask, and be allowed, as before.
// BREAK: askings are taken without limit, or what the record left out is
// lost when the program quits.
#[test]
fn asking_and_leaving_over_and_over_is_rationed() {
    let mut desk = Desk::new(0);
    let (mut lines, mut shown, mut dealt) = (0, 0, 0);
    for _ in 0..100 {
        let asked = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
        dealt += usize::from(desk.asking_code().is_some());
        let left = desk.handle(Event::PhoneGone { conn: PHONE }, at(1));
        lines += asked.iter().chain(&left).filter(|a| matches!(a, Action::Record(_))).count();
        shown += asked.iter().chain(&left).filter(|a| matches!(a, Action::Show(_))).count();
    }
    assert_eq!((dealt, lines, shown), (12, 60, 24));
    let away = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(59));
    assert_eq!(statuses(&away), [(PHONE, vec![2, 18])]);
    assert_eq!(away[1], Action::HangUp { conn: PHONE });
    assert_eq!(Line::TooMany { peer: peer(198) }.to_string().split(' ').next(), Some("TOO"));
    // 89 were turned away; 36 of those lines fitted the record's ration.
    let mut quitting = Desk::new(0);
    for _ in 0..100 {
        quitting.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
        quitting.handle(Event::PhoneGone { conn: PHONE }, at(1));
    }
    let quit = quitting.handle(Event::Typed(Word::Quit), at(2));
    let left_out = Action::Record(Line::HeldBack { count: 52 });
    assert_eq!(quit, [left_out, Action::Record(Line::Stopping), Action::Quit]);
    // A minute on, a phone is taken in and can be allowed.
    let asked = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(61));
    assert!(
        asked.contains(&Action::Show(sss_core::signal::Shown::Question(peer(198)))),
        "{asked:?}"
    );
    let allowed = desk.handle(Event::Typed(allow(&desk)), at(62));
    assert!(allowed.iter().any(|action| matches!(action, Action::OpenDesktop { .. })));
    // Open mode deals no figures and has its passphrase: it has no such limit.
    let mut open = Desk::for_open_mode(0);
    for _ in 0..40 {
        open.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
        open.handle(Event::PhoneGone { conn: PHONE }, at(1));
    }
    let again = open.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(1));
    assert!(again.iter().any(|action| matches!(action, Action::OpenDesktop { .. })));
}

// Design 02, row K4: if a session ends while the button is down, the
// button is let up first, where the pointer last was, before the desktop
// is closed. This holds however the session ends.
// BREAK: a session ends with the button still held down.
#[test]
fn a_held_button_is_let_up_before_the_session_ends() {
    use sss_core::input::{InputEvent, read};
    let press = [2, 0x13, 0x88, 0x09, 0xC4];
    let drag_to = [1, 0x00, 0x64, 0x00, 0xC8];
    let release_there = InputEvent::Release(match read(&drag_to).unwrap() {
        InputEvent::MoveTo(point) => point,
        other => panic!("not a move: {other:?}"),
    });
    let from_phone = |bytes: &[u8]| Event::FromPhone { conn: PHONE, bytes: bytes.to_vec() };
    let endings = |session| {
        [
            Event::PhoneGone { conn: PHONE },
            Event::ChannelBroken { conn: PHONE },
            Event::Typed(Word::Stop),
            Event::Typed(Word::Quit),
            Event::DesktopEnded { session },
            from_phone(&[2, 0, 0]),
            from_phone(&[9, 0, 0, 0, 0]),
            from_phone(&[1, 0x27, 0x11, 0, 0]),
        ]
    };
    for which in 0..8 {
        let (mut desk, session) = live();
        desk.handle(from_phone(&press), at(1));
        desk.handle(from_phone(&drag_to), at(1));
        let ending = endings(session).into_iter().nth(which).unwrap();
        let ending = (format!("{ending:?}"), desk.handle(ending, at(2)));
        let (ending, actions) = (ending.0, ending.1);
        let [Action::Apply(let_up), Action::CloseDesktop { .. }, ..] = actions.as_slice() else {
            panic!("{ending:?}: expected the button let up, then the desktop closed: {actions:?}");
        };
        assert_eq!((let_up.event(), let_up.session()), (release_there, session), "{ending:?}");
        let released = actions.iter().filter(|action| matches!(action, Action::Apply(_))).count();
        assert_eq!(released, 1, "{ending:?}");
    }
}

// Row K4: the button is let up where the pointer really is: at the last
// input that reached the desktop. A move the limit dropped never got
// there; a second press did.
// BREAK: the button is let up somewhere the pointer never went.
#[test]
fn a_held_button_is_let_up_where_the_pointer_really_is() {
    use sss_core::input::{InputEvent, read};
    let from_phone = |bytes: &[u8]| Event::FromPhone { conn: PHONE, bytes: bytes.to_vec() };
    let let_up_at = |desk: &mut Desk| match desk.handle(Event::Typed(Word::Stop), at(2)).first() {
        Some(Action::Apply(let_up)) => let_up.event(),
        other => panic!("no button let up: {other:?}"),
    };
    let point_of = |bytes: &[u8]| match read(bytes).unwrap() {
        InputEvent::MoveTo(point) | InputEvent::Press(point) | InputEvent::Release(point) => point,
        InputEvent::Scroll(_) | InputEvent::Show(_) => panic!("this has no place"),
    };
    // The second fills with moves to one place; the move after is dropped.
    let (mut desk, _) = live();
    desk.handle(from_phone(&[2, 0, 1, 0, 1]), at(1));
    for _ in 0..INPUTS_PER_SECOND {
        assert_eq!(desk.handle(from_phone(&[1, 0, 2, 0, 2]), at(1)).len(), 1);
    }
    assert_eq!(desk.handle(from_phone(&[1, 0, 9, 0, 9]), at(1)), []);
    assert_eq!(let_up_at(&mut desk), InputEvent::Release(point_of(&[1, 0, 2, 0, 2])));
    // A second press without a release between: the pointer is there now.
    let (mut desk, _) = live();
    desk.handle(from_phone(&[2, 0, 1, 0, 1]), at(1));
    desk.handle(from_phone(&[2, 0, 5, 0, 5]), at(1));
    assert_eq!(let_up_at(&mut desk), InputEvent::Release(point_of(&[2, 0, 5, 0, 5])));
}

// Row K4 from the other side: a button that is not held is not let up.
// BREAK: every session ends with a release, held or not.
#[test]
fn a_button_that_is_not_held_is_left_alone() {
    let released = [[2, 0, 0, 0, 0], [3, 0, 0, 0, 0]];
    let only_moved = [[1, 0, 0, 0, 0], [1, 0, 1, 0, 1]];
    for inputs in [&released[..], &only_moved[..], &[]] {
        let (mut desk, _) = live();
        for bytes in inputs {
            desk.handle(Event::FromPhone { conn: PHONE, bytes: bytes.to_vec() }, at(1));
        }
        let actions = desk.handle(Event::Typed(Word::Stop), at(2));
        assert!(matches!(actions[0], Action::CloseDesktop { .. }), "{actions:?}");
    }
}

// Design 03, row S3: scrolls are rationed together with moves; a scroll
// neither lets a held button up nor moves the place it is let up at.
// BREAK: scrolls pass without limit, or disturb a held button.
#[test]
fn a_scroll_is_rationed_and_leaves_a_held_button_alone() {
    use sss_core::input::{InputEvent, Shift, read};
    let from_phone = |bytes: &[u8]| Event::FromPhone { conn: PHONE, bytes: bytes.to_vec() };
    let scroll = [4, 0xFF, 0x9C, 0x00, 0x64];
    let (mut desk, session) = live();
    desk.handle(from_phone(&[2, 0, 7, 0, 7]), at(1));
    let passed = desk.handle(from_phone(&scroll), at(1));
    let [Action::Apply(input)] = passed.as_slice() else { panic!("not passed: {passed:?}") };
    assert_eq!(input.event(), InputEvent::Scroll(Shift::new(-100, 100).unwrap()));
    assert_eq!(input.session(), session);
    for _ in 1..INPUTS_PER_SECOND {
        assert_eq!(desk.handle(from_phone(&[1, 0, 7, 0, 7]), at(1)).len(), 1);
    }
    assert_eq!(desk.handle(from_phone(&scroll), at(1)), []);
    let ended = desk.handle(Event::Typed(Word::Stop), at(2));
    let Some(Action::Apply(let_up)) = ended.first() else { panic!("no button let up") };
    assert_eq!(let_up.event(), read(&[3, 0, 7, 0, 7]).unwrap());
    assert!(format!("{ended:?}").contains("dropped_inputs: 1"), "{ended:?}");
}

// Design 04, row V2: "show this part" is passed to the desktop for a live
// session, is never dropped by the limit on moves, and leaves a held
// button alone.
// BREAK: an asking for a part is dropped, or lets a held button go.
#[test]
fn show_this_part_is_passed_never_dropped_and_leaves_the_button_alone() {
    use sss_core::input::{InputEvent, read};
    let from_phone = |bytes: &[u8]| Event::FromPhone { conn: PHONE, bytes: bytes.to_vec() };
    let show = [5, 0x09, 0xC4, 0, 0, 0x1D, 0x4C, 0x27, 0x10];
    let (mut desk, session) = live();
    desk.handle(from_phone(&[2, 0, 7, 0, 7]), at(1));
    let passed = desk.handle(from_phone(&show), at(1));
    let [Action::Apply(input)] = passed.as_slice() else { panic!("not passed: {passed:?}") };
    let part = Part::new(2500, 0, 7500, 10_000).unwrap();
    assert_eq!((input.event(), input.session()), (InputEvent::Show(part), session));
    for _ in 0..INPUTS_PER_SECOND {
        assert_eq!(desk.handle(from_phone(&[1, 0, 7, 0, 7]), at(1)).len(), 1);
    }
    assert_eq!(desk.handle(from_phone(&[1, 0, 7, 0, 7]), at(1)), []);
    assert_eq!(desk.handle(from_phone(&show), at(1)).len(), 1);
    let ended = desk.handle(Event::Typed(Word::Stop), at(2));
    let Some(Action::Apply(let_up)) = ended.first() else { panic!("no button let up") };
    assert_eq!(let_up.event(), read(&[3, 0, 7, 0, 7]).unwrap());
}
