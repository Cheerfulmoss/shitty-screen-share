//! Keeps the record small when someone on the network is noisy.

use std::time::Duration;

use crate::record::Line;
use crate::signal::Moment;
use crate::tuning::{ASKINGS_PER_MINUTE, RECORD_NOISE_PER_MINUTE};

/// Lets through only so many lines a minute of the kind anyone on the
/// network can cause, and counts the rest.
#[derive(Debug)]
pub struct Ration {
    minute_began: Moment,
    written: u32,
    held_back: u32,
}

impl Default for Ration {
    fn default() -> Ration {
        Ration { minute_began: Moment(Duration::ZERO), written: 0, held_back: 0 }
    }
}

impl Ration {
    /// Mutates. The lines to write now for one noisy line: the line itself
    /// while this minute's share lasts, and before it the count of what
    /// the minute before left out.
    pub fn noise(&mut self, line: Line, now: Moment) -> Vec<Line> {
        let mut lines: Vec<Line> = self.roll(now).into_iter().collect();
        if self.written < RECORD_NOISE_PER_MINUTE {
            self.written += 1;
            lines.push(line);
        } else {
            self.held_back = self.held_back.saturating_add(1);
        }
        lines
    }

    /// Mutates. Once a minute is over, starts the next, and gives the line
    /// that says how many were left out of the one that ended.
    pub fn roll(&mut self, now: Moment) -> Option<Line> {
        if now.0.saturating_sub(self.minute_began.0) < Duration::from_secs(60) {
            return None;
        }
        let count = std::mem::take(&mut self.held_back);
        self.minute_began = now;
        self.written = 0;
        (count > 0).then_some(Line::HeldBack { count })
    }

    /// Mutates. What was left out of the minute now running, said before
    /// the record stops, so that nothing left out goes uncounted.
    pub fn last(&mut self) -> Option<Line> {
        let count = std::mem::take(&mut self.held_back);
        (count > 0).then_some(Line::HeldBack { count })
    }
}

/// Lets only so many askings a minute be taken in.
#[derive(Debug, Default)]
pub struct Askings {
    minute_began: Option<Moment>,
    taken: u32,
}

impl Askings {
    /// Mutates. Whether one more asking may be taken in now.
    pub fn may(&mut self, now: Moment) -> bool {
        let running = self
            .minute_began
            .is_some_and(|began| now.0.saturating_sub(began.0) < Duration::from_secs(60));
        if !running {
            (self.minute_began, self.taken) = (Some(now), 0);
        }
        self.taken += u32::from(self.taken < ASKINGS_PER_MINUTE + 1);
        self.taken <= ASKINGS_PER_MINUTE
    }
}
