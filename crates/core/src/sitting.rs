//! The one session there may be, as the desk keeps it.

use std::collections::VecDeque;
use std::time::Duration;

use crate::code::Code;
use crate::desk::SessionNo;
use crate::input::{InputEvent, Point};
use crate::peer::LanPeer;
use crate::signal::{ConnId, Moment};
use crate::tuning::INPUTS_PER_SECOND;

const ONE_SECOND: Duration = Duration::from_secs(1);

/// An input the desk let through. Only the desk can make one, and only in
/// a live session, so nothing else can reach the pointer (law L2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassedInput {
    pub(crate) event: InputEvent,
    pub(crate) session: SessionNo,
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
pub(crate) enum Step {
    Asked,
    Approved,
    Live,
}

#[derive(Debug)]
pub(crate) struct Sitting {
    pub(crate) step: Step,
    pub(crate) session: SessionNo,
    pub(crate) conn: ConnId,
    pub(crate) peer: LanPeer,
    pub(crate) since: Moment,
    /// The figures this phone was shown; `allow` counts only with them.
    pub(crate) code: Code,
    pub(crate) early_inputs: u32,
    pub(crate) dropped_inputs: u32,
    /// When each move let through in the last second arrived.
    pub(crate) recent_inputs: VecDeque<Moment>,
    /// Where the pointer is while the button is held down (row K4).
    pub(crate) held_at: Option<Point>,
}

impl Sitting {
    /// A sitting that has only just asked.
    pub(crate) fn asked(
        session: SessionNo,
        conn: ConnId,
        peer: LanPeer,
        now: Moment,
        code: Code,
    ) -> Sitting {
        let (early_inputs, dropped_inputs, recent_inputs) = (0, 0, VecDeque::new());
        let step = Step::Asked;
        Sitting {
            step,
            session,
            conn,
            peer,
            since: now,
            code,
            early_inputs,
            dropped_inputs,
            recent_inputs,
            held_at: None,
        }
    }

    /// Mutates. Whether one more move fits in the second ending now; if it
    /// does, it is counted.
    pub(crate) fn move_fits(&mut self, now: Moment) -> bool {
        let recent = &mut self.recent_inputs;
        while recent.front().is_some_and(|then| now.0.saturating_sub(then.0) >= ONE_SECOND) {
            recent.pop_front();
        }
        let fits = recent.len() < INPUTS_PER_SECOND as usize;
        if fits {
            recent.push_back(now);
        }
        fits
    }
}
