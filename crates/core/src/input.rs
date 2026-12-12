//! What the phone may ask the pointer to do (rows E3, E4; design 03, S1).

use crate::frame::Part;
use crate::tuning::SCROLL_STRENGTH_PERCENT;

/// A share of the screen's width or height, from 0 to 1, held in
/// ten-thousandths. A value outside the range cannot be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share(u16);

impl Share {
    /// The value that means the far edge.
    pub const WHOLE: u16 = 10_000;

    /// Pure.
    pub fn new(ten_thousandths: u16) -> Option<Share> {
        (ten_thousandths <= Share::WHOLE).then_some(Share(ten_thousandths))
    }

    /// The pixel this share falls on, along a side `length` pixels long.
    /// Pure. Rounds to the nearest pixel; the far edge is `length - 1`.
    pub fn of(self, length: u32) -> u32 {
        let last = u64::from(length.saturating_sub(1));
        let whole = u64::from(Share::WHOLE);
        ((u64::from(self.0) * last + whole / 2) / whole) as u32
    }
}

/// A point inside the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: Share,
    pub y: Share,
}

/// How far two fingers moved over the picture: signed shares of its
/// width and height, in ten-thousandths. A value outside -1 to 1 cannot
/// be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shift {
    x: i16,
    y: i16,
}

impl Shift {
    /// Pure.
    pub fn new(x: i16, y: i16) -> Option<Shift> {
        let fits = |v: i16| v.unsigned_abs() <= Share::WHOLE;
        (fits(x) && fits(y)).then_some(Shift { x, y })
    }

    /// How far to scroll a screen `width` by `height` points, across and
    /// down, in thousandths of a point. Pure. Against the fingers, so that
    /// the content follows them (row S2).
    fn scroll_of(self, width: u32, height: u32) -> (i64, i64) {
        let along = |share: i16, length: u32| {
            let far = -i64::from(share) * i64::from(length) * i64::from(SCROLL_STRENGTH_PERCENT);
            // Shares are ten-thousandths and the strength is in hundredths:
            // a million in all, of which a thousand is kept.
            far / 1000
        };
        (along(self.x, width), along(self.y, height))
    }
}

/// Scrolling asked for and not yet done. A desktop scrolls by whole points,
/// and one message from slow fingers is often less than one: what is left
/// over is kept here for the next, so that a slow scroll still scrolls.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ScrollOwed {
    across: i64,
    down: i64,
}

impl ScrollOwed {
    /// Nothing owed.
    pub const fn new() -> ScrollOwed {
        ScrollOwed { across: 0, down: 0 }
    }

    /// Mutates: adds what `shift` asks of a screen `width` by `height`
    /// points, and takes out the whole points to scroll now, across and
    /// down.
    pub fn take(&mut self, shift: Shift, width: u32, height: u32) -> (i32, i32) {
        let (across, down) = shift.scroll_of(width, height);
        let whole = |owed: &mut i64, more: i64| {
            *owed += more;
            let points = *owed / 1000;
            *owed -= points * 1000;
            points as i32
        };
        (whole(&mut self.across, across), whole(&mut self.down, down))
    }
}

/// One thing the pointer is asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    MoveTo(Point),
    Press(Point),
    Release(Point),
    Scroll(Shift),
    /// Not the pointer's business but the picture's: which part of the
    /// screen to send (design 04).
    Show(Part),
}

/// Why a message from the phone is not an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadInput {
    Length,
    Kind,
    OutsideScreen,
}

/// Reads one input message. Pure. The shape is fixed: one byte of kind,
/// then big-endian numbers. For a move (1), a press (2) and a release (3)
/// they are x and y in ten-thousandths of the screen; for a scroll (4) the
/// fingers' movement, signed, in the same measure; for "show this part"
/// (5) there are four: left, top, right, bottom.
pub fn read(bytes: &[u8]) -> Result<InputEvent, BadInput> {
    if let &[5, l0, l1, t0, t1, r0, r1, b0, b1] = bytes {
        let edge = u16::from_be_bytes;
        let part = Part::new(edge([l0, l1]), edge([t0, t1]), edge([r0, r1]), edge([b0, b1]));
        return part.map(InputEvent::Show).ok_or(BadInput::OutsideScreen);
    }
    let &[kind, x0, x1, y0, y1] = bytes else {
        return Err(BadInput::Length);
    };
    if kind == 4 {
        let shift = Shift::new(i16::from_be_bytes([x0, x1]), i16::from_be_bytes([y0, y1]));
        return shift.map(InputEvent::Scroll).ok_or(BadInput::OutsideScreen);
    }
    let x = Share::new(u16::from_be_bytes([x0, x1])).ok_or(BadInput::OutsideScreen)?;
    let y = Share::new(u16::from_be_bytes([y0, y1])).ok_or(BadInput::OutsideScreen)?;
    let point = Point { x, y };
    match kind {
        1 => Ok(InputEvent::MoveTo(point)),
        2 => Ok(InputEvent::Press(point)),
        3 => Ok(InputEvent::Release(point)),
        _ => Err(BadInput::Kind),
    }
}
