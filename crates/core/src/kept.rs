//! The newest frame of the screen, kept whole so that any part of it can
//! be cut out when asked for (design 04, rows V4 and V5; law L5: in memory
//! only, replaced by each new frame, gone with the session).

use crate::frame::{Frame, Layout, Part, rows_fit};

/// What a screen last gave: of which frame, counted as they came, and
/// which part of it. A picture is due when a frame has come that was not
/// given, or another part is wanted than was given, even of the same
/// frame: a screen that is not changing sends no new one (row V5).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Given(Option<(u64, Part)>);

impl Given {
    /// Whether `part` of the newest of `came` frames is still to give.
    /// Mutates: if so, it now counts as given.
    pub fn due(&mut self, came: u64, part: Part) -> bool {
        let due = came > 0 && self.0 != Some((came, part));
        if due {
            self.0 = Some((came, part));
        }
        due
    }
}

/// The newest frame's rows as they came, and what they are rows of.
#[derive(Default)]
pub struct Kept {
    rows: Vec<u8>,
    row_length: usize,
    size: (u32, u32),
    layout: Option<Layout>,
    came: u64,
    refused: u32,
    given: Given,
}

impl Kept {
    /// Mutates: keeps these rows in place of the frame kept before, if
    /// they can be the rows of a picture of `size` (row K5); if not, or if
    /// there is no `layout` for them, counts a frame refused and keeps
    /// what it had. The rows change hands: `rows` is left holding the
    /// frame kept before, for the giver to fill with the next one. So a
    /// frame is copied once, by its giver, and not while this is locked.
    pub fn keep(
        &mut self,
        size: (u32, u32),
        layout: Option<Layout>,
        row_length: usize,
        rows: &mut Vec<u8>,
    ) {
        let Some(layout) = layout.filter(|_| rows_fit(size, row_length, rows.len()).is_ok()) else {
            self.refused = self.refused.saturating_add(1);
            return;
        };
        std::mem::swap(&mut self.rows, rows);
        (self.size, self.layout, self.row_length) = (size, Some(layout), row_length);
        self.came += 1;
    }

    /// Mutates: counts a frame that could not even be looked at.
    pub fn refuse(&mut self) {
        self.refused = self.refused.saturating_add(1);
    }

    /// `part` of the frame kept, its longest side no longer than
    /// `longest`, if that is still to give (see `Given`). Mutates: it then
    /// counts as given.
    pub fn take(&mut self, part: Part, longest: u32) -> Option<Frame> {
        if !self.given.due(self.came, part) {
            return None;
        }
        let rows = &self.rows;
        let cut =
            Frame::cut_from_rows(self.size, self.layout?, self.row_length, rows, part, longest);
        // A frame that cannot be cut counts as refused, not as given, so
        // that a screen of nothing but such frames is noticed (row K5).
        if cut.is_err() {
            self.refused = self.refused.saturating_add(1);
        }
        cut.ok()
    }

    /// How many frames were kept so far, and how many refused.
    pub fn came(&self) -> u64 {
        self.came
    }

    pub fn refused(&self) -> u32 {
        self.refused
    }
}
