//! The desk: the one place a session's state changes (rows B, C, E3 to E5,
//! F3). It is told what happened and answers with what to do. It does
//! nothing itself, so every row can be tested without a phone or a desktop.

use crate::code::{Code, Codes};
use crate::console::Word;
use crate::frame::Jpeg;
use crate::input::{self, InputEvent};
use crate::outgoing::{Outgoing, Status};
use crate::peer::LanPeer;
use crate::ration::{Askings, Ration};
use crate::record::{Ending, Line};
use crate::signal::{Action, ConnId, Event, Moment, Shown, Stage};
pub use crate::sitting::PassedInput;
use crate::sitting::{Sitting, Step};
use crate::tuning::ANSWER_WAIT;

/// Which session, counted from 1. Ties a desktop's answers to the session
/// that asked, so a late answer cannot be taken for a newer session's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionNo(u64);

/// Holds the one session there may be (row B6).
#[derive(Debug, Default)]
pub struct Desk {
    sitting: Option<Sitting>,
    sessions_so_far: u64,
    ration: Ration,
    /// Open mode (design 05): a phone that asks is approved at once. It
    /// could only ask because it gave the passphrase.
    open: bool,
    /// Open mode after `stop`: no phone is let in until `open` is typed.
    shut: bool,
    codes: Codes,
    askings: Askings,
}

impl Desk {
    /// A desk whose figures for `allow` start from `seed`, which the
    /// program draws at random.
    pub fn new(seed: u64) -> Desk {
        Desk { codes: Codes::seeded(seed), ..Desk::default() }
    }

    /// A desk for open mode. There is no way to make a desk open later.
    pub fn for_open_mode(seed: u64) -> Desk {
        Desk { open: true, ..Desk::new(seed) }
    }

    /// The figures of the phone that is asking now, if one is.
    pub fn asking_code(&self) -> Option<Code> {
        self.sitting.as_ref().filter(|s| s.step == Step::Asked).map(|s| s.code)
    }

    /// The one mutator. Takes what happened and when; gives what to do, in
    /// the order it must be done.
    pub fn handle(&mut self, event: Event, now: Moment) -> Vec<Action> {
        match event {
            Event::TurnedAway { addr, why } => self.note(Line::TurnedAway { addr, why }, now),
            Event::BadRequest { peer, why } => self.note(Line::BadRequest { peer, why }, now),
            Event::PageServed { peer } => self.note(Line::PageServed { peer }, now),
            Event::Ask { conn, peer } => self.ask(conn, peer, now),
            Event::FromPhone { conn, bytes } => self.phone_sent(conn, &bytes, now),
            Event::ChannelBroken { conn } => self.end_if_conn(conn, Ending::BadMessage, now),
            Event::PhoneGone { conn } => self.end_if_conn(conn, Ending::PhoneLeft, now),
            Event::Typed(word) => self.typed(word, now),
            Event::DesktopOpened { session } => self.desktop_opened(session),
            Event::DesktopDeclined { session } => {
                self.end_if(session, Step::Approved, Ending::DesktopDeclined, now)
            }
            Event::DesktopEnded { session } => {
                self.end_if(session, Step::Live, Ending::DesktopEnded, now)
            }
            Event::Picture { session, jpeg } => self.picture(session, &jpeg),
            Event::Tick => self.tick(now),
        }
    }

    fn ask(&mut self, conn: ConnId, peer: LanPeer, now: Moment) -> Vec<Action> {
        // Turned away, each with its reason: the one place is taken; the
        // door was shut by `stop`; or there were too many askings this
        // minute, each of which would be dealt figures (open mode deals none).
        let away = if self.sitting.is_some() {
            Some((Line::Busy { peer }, Status::Busy))
        } else if self.shut {
            Some((Line::Shut { peer }, Status::Ended(Ending::StoppedOnComputer)))
        } else if !self.open && !self.askings.may(now) {
            Some((Line::TooMany { peer }, Status::TooMany))
        } else {
            None
        };
        if let Some((line, status)) = away {
            let mut actions = self.note(line, now);
            let message = Outgoing::status(status);
            actions.extend([Action::Tell { conn, message }, Action::HangUp { conn }]);
            return actions;
        }
        let code = self.codes.next();
        self.sessions_so_far += 1;
        let session = SessionNo(self.sessions_so_far);
        self.sitting = Some(Sitting::asked(session, conn, peer, now, code));
        let mut actions = self.note(Line::Asked { peer }, now);
        // A flood of askings fills neither the record nor the console:
        // past the ration the question is not shown. The phone still has
        // its figures, so the one meant can be allowed all the same.
        let shown = !actions.is_empty();
        let figures = (!self.open).then_some(code);
        actions.push(Action::Tell { conn, message: Outgoing::asked(figures) });
        if self.open {
            actions.extend(self.approve(now));
        } else if shown {
            actions.push(Action::Show(Shown::Question(peer)));
        }
        actions
    }

    /// The actions that put one noisy line on the record, within its ration.
    fn note(&mut self, line: Line, now: Moment) -> Vec<Action> {
        self.ration.noise(line, now).into_iter().map(Action::Record).collect()
    }

    fn typed(&mut self, word: Word, now: Moment) -> Vec<Action> {
        let step = self.sitting.as_ref().map(|s| s.step);
        match (word, step) {
            (Word::Allow(code), Some(Step::Asked)) if code == self.asking_code() => {
                self.approve(now)
            }
            (Word::Allow(_), Some(Step::Asked)) => vec![Action::Show(Shown::WrongFigures)],
            (Word::Deny, Some(Step::Asked)) => self.end(Ending::Denied, now),
            (Word::Allow(_) | Word::Deny, _) if self.open => vec![Action::Show(Shown::OpenWords)],
            (Word::Allow(_) | Word::Deny, _) => vec![Action::Show(Shown::NothingAsking)],
            (Word::Stop, _) if self.open => {
                // Whoever has the passphrase could be back at once: the
                // door stays shut until it is opened from here.
                self.shut = true;
                let mut actions = self.end(Ending::StoppedOnComputer, now);
                actions.extend([Action::Record(Line::DoorShut), Action::Show(Shown::Shut)]);
                actions
            }
            (Word::Stop, Some(_)) => self.end(Ending::StoppedOnComputer, now),
            (Word::Stop, None) => vec![Action::Show(Shown::NothingToStop)],
            (Word::Open, _) if self.shut => {
                self.shut = false;
                vec![Action::Record(Line::DoorOpened), Action::Show(Shown::Reopened)]
            }
            (Word::Quit, _) => {
                let mut actions = self.end(Ending::Quit, now);
                actions.extend(self.ration.last().map(Action::Record));
                actions.extend([Action::Record(Line::Stopping), Action::Quit]);
                actions
            }
            (Word::Unknown | Word::Open, _) if self.open => vec![Action::Show(Shown::OpenWords)],
            (Word::Unknown | Word::Open, _) => vec![Action::Show(Shown::Words)],
        }
    }

    fn approve(&mut self, now: Moment) -> Vec<Action> {
        let Some(sitting) = self.sitting.as_mut() else {
            return Vec::new();
        };
        sitting.step = Step::Approved;
        sitting.since = now;
        let (conn, peer, session) = (sitting.conn, sitting.peer, sitting.session);
        let stage = if self.open { Stage::LetIn } else { Stage::Approved };
        vec![
            Action::Record(Line::Allowed { peer, by_phrase: self.open }),
            Action::Tell { conn, message: Outgoing::status(Status::Approved) },
            Action::OpenDesktop { session },
            Action::Show(Shown::Stage { peer, stage }),
        ]
    }

    fn desktop_opened(&mut self, session: SessionNo) -> Vec<Action> {
        match self.sitting.as_mut() {
            Some(s) if s.session == session && s.step == Step::Approved => {
                s.step = Step::Live;
                let (conn, peer) = (s.conn, s.peer);
                vec![
                    Action::Record(Line::Live { peer }),
                    Action::Tell { conn, message: Outgoing::status(Status::Live) },
                    Action::Show(Shown::Stage { peer, stage: Stage::Live }),
                ]
            }
            // A yes that came too late: nobody is waiting for it any more.
            _ => vec![Action::CloseDesktop { session }],
        }
    }

    fn picture(&mut self, session: SessionNo, jpeg: &Jpeg) -> Vec<Action> {
        match self.sitting.as_ref() {
            Some(s) if s.session == session && s.step == Step::Live => {
                vec![Action::Tell { conn: s.conn, message: Outgoing::picture(jpeg) }]
            }
            _ => Vec::new(),
        }
    }

    fn phone_sent(&mut self, conn: ConnId, bytes: &[u8], now: Moment) -> Vec<Action> {
        let Some(sitting) = self.sitting.as_mut().filter(|s| s.conn == conn) else {
            return Vec::new();
        };
        if sitting.step != Step::Live {
            sitting.early_inputs = sitting.early_inputs.saturating_add(1);
            return Vec::new();
        }
        let Ok(event) = input::read(bytes) else {
            return self.end(Ending::BadMessage, now);
        };
        // Moves and scrolls are rationed. A press or a release always
        // passes: a dropped release would leave the button held down. So
        // does "show this part": the phone says it once, and one dropped
        // would leave the wrong picture up; the phone sends few.
        let rationed = matches!(event, InputEvent::MoveTo(_) | InputEvent::Scroll(_));
        if rationed && !sitting.move_fits(now) {
            sitting.dropped_inputs = sitting.dropped_inputs.saturating_add(1);
            return Vec::new();
        }
        sitting.held_at = match event {
            InputEvent::Press(point) => Some(point),
            InputEvent::MoveTo(point) => sitting.held_at.map(|_| point),
            InputEvent::Release(_) => None,
            InputEvent::Scroll(_) | InputEvent::Show(_) => sitting.held_at,
        };
        vec![Action::Apply(PassedInput { event, session: sitting.session })]
    }

    fn tick(&mut self, now: Moment) -> Vec<Action> {
        let mut actions: Vec<Action> =
            self.ration.roll(now).map(Action::Record).into_iter().collect();
        let waited_out = self.sitting.as_ref().is_some_and(|s| {
            s.step != Step::Live && now.0.saturating_sub(s.since.0) >= ANSWER_WAIT
        });
        if waited_out {
            actions.extend(self.end(Ending::NoAnswer, now));
        }
        actions
    }

    fn end_if_conn(&mut self, conn: ConnId, why: Ending, now: Moment) -> Vec<Action> {
        match self.sitting.as_ref() {
            Some(s) if s.conn == conn => self.end(why, now),
            _ => Vec::new(),
        }
    }

    fn end_if(&mut self, session: SessionNo, step: Step, why: Ending, now: Moment) -> Vec<Action> {
        match self.sitting.as_ref() {
            Some(s) if s.session == session && s.step == step => self.end(why, now),
            _ => Vec::new(),
        }
    }

    /// Ends the session, if there is one. The desktop is closed first, so
    /// the screen and the input are gone before the phone is told (row C3).
    fn end(&mut self, why: Ending, now: Moment) -> Vec<Action> {
        let Some(s) = self.sitting.take() else {
            return Vec::new();
        };
        let mut actions = Vec::new();
        // A button still held is let up before anything else, so that no
        // session ends with the computer's button stuck down (row K4).
        if let Some(point) = s.held_at {
            let event = InputEvent::Release(point);
            actions.push(Action::Apply(PassedInput { event, session: s.session }));
        }
        if s.step != Step::Asked {
            actions.push(Action::CloseDesktop { session: s.session });
        }
        actions.extend([
            Action::Tell { conn: s.conn, message: Outgoing::status(Status::Ended(why)) },
            Action::HangUp { conn: s.conn },
        ]);
        let (early_inputs, dropped_inputs) = (s.early_inputs, s.dropped_inputs);
        let line = Line::Ended { peer: s.peer, why, early_inputs, dropped_inputs };
        // A phone that asks and leaves at once can do so over and over
        // with nobody at the computer: those endings are rationed.
        let left_unasked = matches!(why, Ending::PhoneLeft | Ending::BadMessage);
        let noted = if s.step == Step::Asked && left_unasked {
            self.note(line, now)
        } else {
            vec![Action::Record(line)]
        };
        // What is rationed away from the record is not shown either.
        let shown = !noted.is_empty();
        actions.extend(noted);
        if shown {
            actions.push(Action::Show(Shown::Stage { peer: s.peer, stage: Stage::Ended(why) }));
        }
        actions
    }
}
