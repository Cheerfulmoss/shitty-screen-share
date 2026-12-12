//! The one session there may be, as the desk keeps it.

use std::collections::VecDeque;
use std::time::Duration;

use crate::desk::SessionNo;
use crate::input::Point;
use crate::peer::LanPeer;
use crate::signal::{ConnId, Moment};
use crate::tuning::INPUTS_PER_SECOND;

const ONE_SECOND: Duration = Duration::from_secs(1);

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
    pub(crate) early_inputs: u32,
    pub(crate) dropped_inputs: u32,
    /// When each move let through in the last second arrived.
    pub(crate) recent_inputs: VecDeque<Moment>,
    /// Where the pointer is while the button is held down (row K4).
    pub(crate) held_at: Option<Point>,
}

impl Sitting {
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
