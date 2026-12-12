//! What the phone may ask the pointer to do (rows E3, E4).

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

/// One thing the pointer is asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputEvent {
    MoveTo(Point),
    Press(Point),
    Release(Point),
}

/// Why a message from the phone is not an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadInput {
    Length,
    Kind,
    OutsideScreen,
}

/// The one length an input message may have: kind, x, y.
pub const INPUT_LENGTH: usize = 5;

/// Reads one input message. Pure. The shape is fixed: one byte of kind
/// (1 move, 2 press, 3 release), then x and y as big-endian ten-thousandths.
pub fn read(bytes: &[u8]) -> Result<InputEvent, BadInput> {
    let &[kind, x0, x1, y0, y1] = bytes else {
        return Err(BadInput::Length);
    };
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
