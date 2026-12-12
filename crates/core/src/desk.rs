//! The desk: the one place a session's state changes (rows B, C, E3 to E5,
//! F3). It is told what happened and answers with what to do. It does
//! nothing itself, so every row can be tested without a phone or a desktop.

use std::time::Duration;

use crate::console::Word;
use crate::frame::Jpeg;
use crate::input::{self, InputEvent};
use crate::outgoing::{
    Outgoing, STATUS_APPROVED, STATUS_ASKED, STATUS_BUSY, STATUS_LIVE, status_of,
};
use crate::peer::LanPeer;
use crate::record::{Ending, Line};
use crate::signal::{Action, ConnId, Event, Moment, Shown, Stage};
use crate::tuning::{ANSWER_WAIT, INPUTS_PER_SECOND};

/// Which session, counted from 1. Ties a desktop's answers to the session
/// that asked, so a late answer cannot be taken for a newer session's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionNo(u64);

/// An input the desk let through. Only the desk can make one, and only in
/// a live session, so nothing else can reach the pointer (law L2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassedInput {
    event: InputEvent,
    session: SessionNo,
}

impl PassedInput {
    pub fn event(&self) -> InputEvent {
        self.event
    }

    pub fn session(&self) -> SessionNo {
        self.session
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Asked,
    Approved,
    Live,
}

#[derive(Debug)]
struct Sitting {
    step: Step,
    session: SessionNo,
    conn: ConnId,
    peer: LanPeer,
    since: Moment,
    early_inputs: u32,
    dropped_inputs: u32,
    second_began: Moment,
    inputs_this_second: u32,
}

/// Holds the one session there may be (row B6).
#[derive(Debug, Default)]
pub struct Desk {
    sitting: Option<Sitting>,
    sessions_so_far: u64,
}

impl Desk {
    pub fn new() -> Desk {
        Desk::default()
    }

    /// The one mutator. Takes what happened and when; gives what to do, in
    /// the order it must be done.
    pub fn handle(&mut self, event: Event, now: Moment) -> Vec<Action> {
        match event {
            Event::TurnedAway { addr, why } => vec![Action::Record(Line::TurnedAway { addr, why })],
            Event::BadRequest { peer, why } => vec![Action::Record(Line::BadRequest { peer, why })],
            Event::PageServed { peer } => vec![Action::Record(Line::PageServed { peer })],
            Event::Ask { conn, peer } => self.ask(conn, peer, now),
            Event::FromPhone { conn, bytes } => self.from_phone(conn, &bytes, now),
            Event::ChannelBroken { conn } => self.end_if_conn(conn, Ending::BadMessage),
            Event::PhoneGone { conn } => self.end_if_conn(conn, Ending::PhoneLeft),
            Event::Typed(word) => self.typed(word, now),
            Event::DesktopOpened { session } => self.desktop_opened(session),
            Event::DesktopDeclined { session } => {
                self.end_if(session, Step::Approved, Ending::DesktopDeclined)
            }
            Event::DesktopEnded { session } => {
                self.end_if(session, Step::Live, Ending::DesktopEnded)
            }
            Event::Picture { session, jpeg } => self.picture(session, &jpeg),
            Event::Tick => self.tick(now),
        }
    }

    fn ask(&mut self, conn: ConnId, peer: LanPeer, now: Moment) -> Vec<Action> {
        if self.sitting.is_some() {
            return vec![
                Action::Record(Line::Busy { peer }),
                Action::Tell {
                    conn,
                    message: Outgoing::status(STATUS_BUSY),
                },
                Action::HangUp { conn },
            ];
        }
        self.sessions_so_far += 1;
        self.sitting = Some(Sitting {
            step: Step::Asked,
            session: SessionNo(self.sessions_so_far),
            conn,
            peer,
            since: now,
            early_inputs: 0,
            dropped_inputs: 0,
            second_began: now,
            inputs_this_second: 0,
        });
        vec![
            Action::Record(Line::Asked { peer }),
            Action::Tell {
                conn,
                message: Outgoing::status(STATUS_ASKED),
            },
            Action::Show(Shown::Question(peer)),
        ]
    }

    fn typed(&mut self, word: Word, now: Moment) -> Vec<Action> {
        let step = self.sitting.as_ref().map(|s| s.step);
        match (word, step) {
            (Word::Allow, Some(Step::Asked)) => self.approve(now),
            (Word::Deny, Some(Step::Asked)) => self.end(Ending::Denied),
            (Word::Allow | Word::Deny, _) => vec![Action::Show(Shown::NothingAsking)],
            (Word::Stop, Some(_)) => self.end(Ending::StoppedOnComputer),
            (Word::Stop, None) => vec![Action::Show(Shown::NothingToStop)],
            (Word::Quit, _) => {
                let mut actions = self.end(Ending::Quit);
                actions.extend([Action::Record(Line::Stopping), Action::Quit]);
                actions
            }
            (Word::Unknown, _) => vec![Action::Show(Shown::Words)],
        }
    }

    fn approve(&mut self, now: Moment) -> Vec<Action> {
        let Some(sitting) = self.sitting.as_mut() else {
            return Vec::new();
        };
        sitting.step = Step::Approved;
        sitting.since = now;
        let (conn, peer, session) = (sitting.conn, sitting.peer, sitting.session);
        vec![
            Action::Record(Line::Allowed { peer }),
            Action::Tell {
                conn,
                message: Outgoing::status(STATUS_APPROVED),
            },
            Action::OpenDesktop { session },
            Action::Show(Shown::Stage {
                peer,
                stage: Stage::Approved,
            }),
        ]
    }

    fn desktop_opened(&mut self, session: SessionNo) -> Vec<Action> {
        match self.sitting.as_mut() {
            Some(s) if s.session == session && s.step == Step::Approved => {
                s.step = Step::Live;
                let (conn, peer) = (s.conn, s.peer);
                vec![
                    Action::Record(Line::Live { peer }),
                    Action::Tell {
                        conn,
                        message: Outgoing::status(STATUS_LIVE),
                    },
                    Action::Show(Shown::Stage {
                        peer,
                        stage: Stage::Live,
                    }),
                ]
            }
            // A yes that came too late: nobody is waiting for it any more.
            _ => vec![Action::CloseDesktop { session }],
        }
    }

    fn picture(&mut self, session: SessionNo, jpeg: &Jpeg) -> Vec<Action> {
        match self.sitting.as_ref() {
            Some(s) if s.session == session && s.step == Step::Live => {
                vec![Action::Tell {
                    conn: s.conn,
                    message: Outgoing::picture(jpeg),
                }]
            }
            _ => Vec::new(),
        }
    }

    fn from_phone(&mut self, conn: ConnId, bytes: &[u8], now: Moment) -> Vec<Action> {
        let Some(sitting) = self.sitting.as_mut().filter(|s| s.conn == conn) else {
            return Vec::new();
        };
        if sitting.step != Step::Live {
            sitting.early_inputs = sitting.early_inputs.saturating_add(1);
            return Vec::new();
        }
        let Ok(event) = input::read(bytes) else {
            return self.end(Ending::BadMessage);
        };
        if now.0.saturating_sub(sitting.second_began.0) >= Duration::from_secs(1) {
            sitting.second_began = now;
            sitting.inputs_this_second = 0;
        }
        if sitting.inputs_this_second >= INPUTS_PER_SECOND {
            sitting.dropped_inputs = sitting.dropped_inputs.saturating_add(1);
            return Vec::new();
        }
        sitting.inputs_this_second += 1;
        vec![Action::Apply(PassedInput {
            event,
            session: sitting.session,
        })]
    }

    fn tick(&mut self, now: Moment) -> Vec<Action> {
        let waited_out = self.sitting.as_ref().is_some_and(|s| {
            s.step != Step::Live && now.0.saturating_sub(s.since.0) >= ANSWER_WAIT
        });
        if waited_out {
            self.end(Ending::NoAnswer)
        } else {
            Vec::new()
        }
    }

    fn end_if_conn(&mut self, conn: ConnId, why: Ending) -> Vec<Action> {
        match self.sitting.as_ref() {
            Some(s) if s.conn == conn => self.end(why),
            _ => Vec::new(),
        }
    }

    fn end_if(&mut self, session: SessionNo, step: Step, why: Ending) -> Vec<Action> {
        match self.sitting.as_ref() {
            Some(s) if s.session == session && s.step == step => self.end(why),
            _ => Vec::new(),
        }
    }

    /// Ends the session, if there is one. The desktop is closed first, so
    /// the screen and the input are gone before the phone is told (row C3).
    fn end(&mut self, why: Ending) -> Vec<Action> {
        let Some(s) = self.sitting.take() else {
            return Vec::new();
        };
        let mut actions = Vec::new();
        if s.step != Step::Asked {
            actions.push(Action::CloseDesktop { session: s.session });
        }
        actions.extend([
            Action::Tell {
                conn: s.conn,
                message: Outgoing::status(status_of(why)),
            },
            Action::HangUp { conn: s.conn },
            Action::Record(Line::Ended {
                peer: s.peer,
                why,
                early_inputs: s.early_inputs,
                dropped_inputs: s.dropped_inputs,
            }),
            Action::Show(Shown::Stage {
                peer: s.peer,
                stage: Stage::Ended(why),
            }),
        ]);
        actions
    }
}
