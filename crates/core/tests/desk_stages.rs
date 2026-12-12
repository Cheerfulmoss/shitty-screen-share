//! Design 01: what the desk decides. Rows B and C: the stages of a session.

mod common;

use common::*;
use sss_core::code::Code;
use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::record::{Ending, Line};
use sss_core::signal::{Action, Event, Shown, Stage};
use sss_core::tuning::ANSWER_WAIT;

// Rows B1, C1: asking.
// BREAK: a request does not put the question on the console.
#[test]
fn a_request_puts_the_question_on_the_computer() {
    let mut desk = Desk::new();
    let actions = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(0));
    assert_eq!(actions.len(), 3);
    assert_eq!(actions[0], Action::Record(Line::Asked { peer: peer(198) }));
    assert_eq!(statuses(&actions), [(PHONE, vec![2, 1])]);
    assert_eq!(actions[2], Action::Show(Shown::Question(peer(198))));
}

// Row B2: only `allow` typed on the computer approves.
// BREAK: something the phone sends, or a desktop answer, opens the desktop.
#[test]
fn nothing_but_allow_on_the_computer_approves() {
    let mut desk = asked();
    let (_, old_session) = live();
    let tries = [
        Event::FromPhone { conn: PHONE, bytes: b"allow".to_vec() },
        Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() },
        Event::DesktopOpened { session: old_session },
        Event::Picture { session: old_session, jpeg: jpeg() },
        Event::Typed(Word::Unknown),
        Event::Tick,
    ];
    for event in tries {
        let actions = desk.handle(event, at(1));
        let opens = actions.iter().any(|a| matches!(a, Action::OpenDesktop { .. }));
        let applies = actions.iter().any(|a| matches!(a, Action::Apply(_)));
        assert!(!opens && !applies, "{actions:?}");
    }
    let actions = desk.handle(Event::Typed(allow(&desk)), at(2));
    assert_eq!(actions[0], Action::Record(Line::Allowed { peer: peer(198), by_phrase: false }));
    assert_eq!(statuses(&actions), [(PHONE, vec![2, 2])]);
    assert!(matches!(actions[2], Action::OpenDesktop { .. }));
    assert_eq!(actions[3], Action::Show(Shown::Stage { peer: peer(198), stage: Stage::Approved }));
}

// Row B3: only the desktop's own yes makes the session live.
// BREAK: approval on the console alone makes the session live.
#[test]
fn only_the_desktops_yes_makes_it_live() {
    let (mut desk, session) = approved();
    assert_eq!(desk.handle(Event::Picture { session, jpeg: jpeg() }, at(1)), []);
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, at(1)), []);
    let actions = desk.handle(Event::DesktopOpened { session }, at(2));
    assert_eq!(actions[0], Action::Record(Line::Live { peer: peer(198) }));
    assert_eq!(statuses(&actions), [(PHONE, vec![2, 3])]);
    assert_eq!(actions[2], Action::Show(Shown::Stage { peer: peer(198), stage: Stage::Live }));
}

// Row B4: before Live, input is dropped and counted for the record.
// BREAK: early input is applied, or is not counted.
#[test]
fn input_before_live_is_dropped_and_counted() {
    let mut desk = asked();
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, at(1)), []);
    let session = session_of(&desk.handle(Event::Typed(allow(&desk)), at(1)));
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, at(1)), []);
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: vec![9] }, at(1)), []);
    let scroll = vec![4, 0, 9, 0, 9];
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: scroll }, at(1)), []);
    let show = vec![5, 0, 0, 0, 0, 0x27, 0x10, 0x27, 0x10];
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: show }, at(1)), []);
    desk.handle(Event::DesktopOpened { session }, at(1));
    let actions = desk.handle(Event::Typed(Word::Stop), at(2));
    let line = Line::Ended {
        peer: peer(198),
        why: Ending::StoppedOnComputer,
        early_inputs: 5,
        dropped_inputs: 0,
    };
    assert!(actions.contains(&Action::Record(line)), "{actions:?}");
}

// Row B5: deny.
// BREAK: deny is ignored, or tells the phone the wrong thing.
#[test]
fn deny_ends_the_request() {
    let mut desk = asked();
    let actions = desk.handle(Event::Typed(Word::Deny), at(1));
    assert_eq!(ended(&actions), Some(Ending::Denied));
    assert_eq!(statuses(&actions), [(PHONE, vec![2, 10])]);
    assert!(actions.contains(&Action::HangUp { conn: PHONE }));
    assert!(!actions.iter().any(|a| matches!(a, Action::CloseDesktop { .. })));
    // The session is over: a late allow approves nothing.
    assert_eq!(
        desk.handle(Event::Typed(allow(&desk)), at(2)),
        [Action::Show(Shown::NothingAsking)]
    );
}

// Row B5: 60 seconds without an answer.
// BREAK: the wait never runs out, or runs out early.
#[test]
fn a_request_nobody_answers_runs_out() {
    let wait = ANSWER_WAIT.as_secs();
    assert_eq!(wait, 60);
    let mut desk = asked();
    assert_eq!(desk.handle(Event::Tick, at(wait - 1)), []);
    let actions = desk.handle(Event::Tick, at(wait));
    assert_eq!(ended(&actions), Some(Ending::NoAnswer));
    assert_eq!(statuses(&actions), [(PHONE, vec![2, 11])]);
}

// Rows B5, C2: the 60 seconds are for answering. A live session has no
// time limit: an hour of ticks does not end it.
// BREAK: the timer also ends a live session.
#[test]
fn a_live_session_does_not_run_out() {
    let (mut desk, _) = live();
    for seconds in [59, 60, 61, 3_600] {
        assert_eq!(desk.handle(Event::Tick, at(seconds)), [], "at {seconds} s");
    }
    let actions = desk.handle(Event::Typed(Word::Stop), at(3_601));
    assert_eq!(ended(&actions), Some(Ending::StoppedOnComputer));
}

// Row B5: the desktop's dialog has its own 60 seconds, from the approval.
// BREAK: the wait for the desktop is measured from the request, or is endless.
#[test]
fn an_approval_the_desktop_never_answers_runs_out() {
    let mut desk = asked();
    let session = session_of(&desk.handle(Event::Typed(allow(&desk)), at(50)));
    assert_eq!(desk.handle(Event::Tick, at(109)), []);
    let actions = desk.handle(Event::Tick, at(110));
    assert_eq!(ended(&actions), Some(Ending::NoAnswer));
    assert_eq!(actions[0], Action::CloseDesktop { session });
}

// Row B5: a closed desktop dialog.
// BREAK: the desktop's no leaves the session waiting.
#[test]
fn the_desktops_no_ends_the_session() {
    let (mut desk, session) = approved();
    let actions = desk.handle(Event::DesktopDeclined { session }, at(1));
    assert_eq!(ended(&actions), Some(Ending::DesktopDeclined));
    assert_eq!(statuses(&actions), [(PHONE, vec![2, 13])]);
}

// Row B6: one session at a time, at every stage.
// BREAK: a second request replaces the first, or reaches the prompt.
#[test]
fn a_second_request_is_refused_and_never_reaches_the_prompt() {
    let (mut live_desk, _) = live();
    let (mut approved_desk, _) = approved();
    for desk in [&mut asked(), &mut approved_desk, &mut live_desk] {
        let actions = desk.handle(Event::Ask { conn: OTHER, peer: peer(77) }, at(1));
        assert_eq!(actions[0], Action::Record(Line::Busy { peer: peer(77) }));
        assert_eq!(statuses(&actions), [(OTHER, vec![2, 15])]);
        assert_eq!(actions[2], Action::HangUp { conn: OTHER });
        assert_eq!(actions.len(), 3);
        // The first session is untouched: it can still be stopped, by name.
        let stop = desk.handle(Event::Typed(Word::Stop), at(2));
        assert!(stop.contains(&Action::HangUp { conn: PHONE }));
    }
}

// Row B7: an approval is for one session.
// BREAK: a yes meant for an earlier session makes a later one live.
#[test]
fn a_new_request_asks_again_and_an_old_yes_does_not_count() {
    let (mut desk, first) = approved();
    desk.handle(Event::Typed(Word::Stop), at(1));
    let actions = desk.handle(Event::Ask { conn: OTHER, peer: peer(198) }, at(2));
    assert!(actions.contains(&Action::Show(Shown::Question(peer(198)))));
    let second = session_of(&desk.handle(Event::Typed(allow(&desk)), at(3)));
    assert_ne!(first, second);
    // The first session's desktop says yes only now. It is closed, not used.
    let late = desk.handle(Event::DesktopOpened { session: first }, at(4));
    assert_eq!(late, [Action::CloseDesktop { session: first }]);
    assert_eq!(desk.handle(Event::Picture { session: second, jpeg: jpeg() }, at(4)), []);
}

// Row C1: the console shows the session at every stage, with the address.
// BREAK: a stage change is not shown.
#[test]
fn every_stage_is_shown_on_the_computer() {
    let mut desk = Desk::new();
    let mut shown = Vec::new();
    let mut run = |desk: &mut Desk, event| {
        let actions = desk.handle(event, at(0));
        let on_console = |a: &Action| match a {
            Action::Show(s) => Some(*s),
            _ => None,
        };
        shown.extend(actions.iter().filter_map(on_console));
        actions
    };
    run(&mut desk, Event::Ask { conn: PHONE, peer: peer(198) });
    let allow = Event::Typed(allow(&desk));
    let session = session_of(&run(&mut desk, allow));
    run(&mut desk, Event::DesktopOpened { session });
    run(&mut desk, Event::Typed(Word::Stop));
    let stage = |stage| Shown::Stage { peer: peer(198), stage };
    assert_eq!(
        shown,
        [
            Shown::Question(peer(198)),
            stage(Stage::Approved),
            stage(Stage::Live),
            stage(Stage::Ended(Ending::StoppedOnComputer)),
        ]
    );
}

// Row C2: each way a live session ends.
// BREAK: one of these no longer ends the session.
#[test]
fn a_live_session_ends_in_each_of_the_ways() {
    let ways = |session| {
        [
            (Event::Typed(Word::Stop), Ending::StoppedOnComputer, 12),
            (Event::Typed(Word::Quit), Ending::Quit, 17),
            (Event::PhoneGone { conn: PHONE }, Ending::PhoneLeft, 14),
            (Event::DesktopEnded { session }, Ending::DesktopEnded, 14),
            (Event::ChannelBroken { conn: PHONE }, Ending::BadMessage, 16),
        ]
    };
    for index in 0..5 {
        let (mut desk, session) = live();
        let (event, why, code) = ways(session).into_iter().nth(index).unwrap();
        let actions = desk.handle(event, at(5));
        assert_eq!(ended(&actions), Some(why));
        assert_eq!(statuses(&actions), [(PHONE, vec![2, code])]);
        let stage = Stage::Ended(why);
        assert!(actions.contains(&Action::Show(Shown::Stage { peer: peer(198), stage })));
    }
}

// Row C2: quit also stops the program.
// BREAK: quit ends the session but leaves the program running.
#[test]
fn quit_stops_the_program_after_ending_the_session() {
    let (mut desk, _) = live();
    let actions = desk.handle(Event::Typed(Word::Quit), at(1));
    assert_eq!(actions.last(), Some(&Action::Quit));
    assert_eq!(Desk::new().handle(Event::Typed(Word::Quit), at(1)).last(), Some(&Action::Quit));
}

// Row C3: the desktop is closed before the phone is told and let go.
// BREAK: the connection is closed first, leaving the desktop open behind it.
#[test]
fn ending_closes_the_desktop_first() {
    let (mut desk, session) = live();
    let actions = desk.handle(Event::Typed(Word::Stop), at(1));
    let place = |wanted: fn(&Action) -> bool| actions.iter().position(wanted).unwrap();
    let close = place(|a| matches!(a, Action::CloseDesktop { .. }));
    assert_eq!(actions[close], Action::CloseDesktop { session });
    assert!(close < place(|a| matches!(a, Action::Tell { .. })));
    assert!(close < place(|a| matches!(a, Action::HangUp { .. })));
}

// Row C4: after the end, nothing more goes either way.
// BREAK: the session's state is kept after it ends.
#[test]
fn after_the_end_nothing_is_sent_or_applied() {
    let (mut desk, session) = live();
    desk.handle(Event::Typed(Word::Stop), at(1));
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, at(1)), []);
    assert_eq!(desk.handle(Event::Picture { session, jpeg: jpeg() }, at(1)), []);
    assert_eq!(desk.handle(Event::PhoneGone { conn: PHONE }, at(1)), []);
    assert_eq!(desk.handle(Event::DesktopEnded { session }, at(1)), []);
}

// Row B4 from the other side: in a live session a good input is applied,
// and it is the input that was sent.
// BREAK: the input applied is not the one read from the message.
#[test]
fn a_good_input_in_a_live_session_is_applied() {
    let (mut desk, session) = live();
    let actions = desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, at(1));
    let [Action::Apply(passed)] = actions.as_slice() else {
        panic!("expected one input, got {actions:?}");
    };
    assert_eq!(passed.event(), sss_core::input::read(&MOVE).unwrap());
    assert_eq!(passed.session(), session);
}

// Rows B6, E6: another connection can neither steer nor end the session.
// BREAK: messages are taken from any connection, not only the session's.
#[test]
fn another_connection_cannot_touch_the_session() {
    let (mut desk, _) = live();
    assert_eq!(desk.handle(Event::FromPhone { conn: OTHER, bytes: MOVE.to_vec() }, at(1)), []);
    assert_eq!(desk.handle(Event::FromPhone { conn: OTHER, bytes: vec![] }, at(1)), []);
    assert_eq!(desk.handle(Event::PhoneGone { conn: OTHER }, at(1)), []);
    assert_eq!(desk.handle(Event::ChannelBroken { conn: OTHER }, at(1)), []);
    assert_eq!(desk.handle(Event::FromPhone { conn: PHONE, bytes: MOVE.to_vec() }, at(1)).len(), 1);
}

// Row C1: words typed when they mean nothing say so and change nothing.
// BREAK: stop with no session, or an unknown word, does something.
#[test]
fn words_that_do_not_apply_only_get_a_hint() {
    let mut desk = Desk::new();
    assert_eq!(desk.handle(Event::Typed(Word::Stop), at(0)), [Action::Show(Shown::NothingToStop)]);
    assert_eq!(
        desk.handle(Event::Typed(allow(&desk)), at(0)),
        [Action::Show(Shown::NothingAsking)]
    );
    assert_eq!(desk.handle(Event::Typed(Word::Unknown), at(0)), [Action::Show(Shown::Words)]);
    let (mut desk, _) = live();
    assert_eq!(
        desk.handle(Event::Typed(allow(&desk)), at(0)),
        [Action::Show(Shown::NothingAsking)]
    );
}

// R17: `allow` counts only with the four figures the asking phone was
// sent. The console knows a phone by its address alone, which another
// device can borrow; the figures are on the phone in the owner's hand.
// Without them, with others, or with those of an earlier asking, nobody
// is let in and the question stands; a desk seeded otherwise gives others.
// BREAK: `allow` lets in whoever is asking, whichever phone was meant.
#[test]
fn allow_counts_only_with_the_figures_of_the_phone_that_is_asking() {
    let mut desk = Desk::new().with_codes(41);
    let asked = desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(0));
    let Some(Action::Tell { message, .. }) = asked.get(1) else { panic!("{asked:?}") };
    let [2, 1, high, low] = message.bytes() else { panic!("{message:?}") };
    let figures = format!("{:04}", u16::from_be_bytes([*high, *low]));
    let first = Code::typed(&figures);
    assert_eq!((first.is_some(), desk.asking_code()), (true, first));
    let other = Code::typed(if figures == "0000" { "0001" } else { "0000" });
    for wrong in [None, other] {
        let actions = desk.handle(Event::Typed(Word::Allow(wrong)), at(1));
        assert_eq!(actions, [Action::Show(Shown::WrongFigures)]);
    }
    // Another phone asks in the first one's place: the first one's figures
    // do not let it in.
    desk.handle(Event::PhoneGone { conn: PHONE }, at(2));
    desk.handle(Event::Ask { conn: OTHER, peer: peer(77) }, at(3));
    assert_ne!(desk.asking_code(), first);
    let stale = desk.handle(Event::Typed(Word::Allow(first)), at(4));
    assert_eq!(stale, [Action::Show(Shown::WrongFigures)]);
    let right = desk.handle(Event::Typed(allow(&desk)), at(5));
    assert!(right.iter().any(|action| matches!(action, Action::OpenDesktop { .. })));
    assert_eq!(desk.asking_code(), None);
    let mut elsewhere = Desk::new().with_codes(42);
    elsewhere.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(0));
    assert_ne!(elsewhere.asking_code(), first);
}
