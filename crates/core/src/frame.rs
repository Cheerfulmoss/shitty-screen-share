//! The screen as it passes through (law L5, rows F1 to F3). Nothing here
//! can be written to disk: the file module takes none of these types.

use std::borrow::Cow;
use std::fmt;

/// The order of the four bytes of each pixel. The fourth is always ignored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Rgbx,
    Bgrx,
}

/// One picture of the screen, in memory only.
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    width: u32,
    height: u32,
    layout: Layout,
    pixels: Vec<u8>,
}

/// Why some bytes are not a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadFrame {
    Empty,
    TooLarge,
    WrongLength,
    /// The rows handed over are shorter than the frame's size needs.
    RowsTooShort,
    /// More rows were handed over than the frame's size says it has.
    TooManyRows,
}

/// The longest side a frame may have. JPEG cannot hold more.
pub const SIDE_MAX: u32 = 65_535;

impl Frame {
    /// Pure. Refuses a frame whose bytes do not match its size.
    pub fn new(
        width: u32,
        height: u32,
        layout: Layout,
        pixels: Vec<u8>,
    ) -> Result<Frame, BadFrame> {
        if width == 0 || height == 0 {
            return Err(BadFrame::Empty);
        }
        if width > SIDE_MAX || height > SIDE_MAX {
            return Err(BadFrame::TooLarge);
        }
        if pixels.len() as u64 != u64::from(width) * u64::from(height) * 4 {
            return Err(BadFrame::WrongLength);
        }
        Ok(Frame { width, height, layout, pixels })
    }

    /// A frame from rows that may each carry unused bytes at the end, as
    /// screens hand them over: `row_length` bytes a row, of which the first
    /// `width * 4` are pixels; the last row may stop after its pixels.
    /// Pure. Refuses bytes that are too few for the frame or more than its
    /// rows can account for; never guesses (row K5).
    pub fn from_rows(
        size: (u32, u32),
        layout: Layout,
        row_length: usize,
        rows: &[u8],
    ) -> Result<Frame, BadFrame> {
        Frame::shrunk_from_rows(size, layout, row_length, rows, SIDE_MAX)
    }

    /// As `from_rows`, but the frame made has its longest side no longer
    /// than `longest`, taking the nearest pixels as `shrunk_to` does. The
    /// big frame is never copied whole: a screen hands over tens of
    /// megabytes sixty times a second, and a fraction of that is sent on.
    pub fn shrunk_from_rows(
        (width, height): (u32, u32),
        layout: Layout,
        row_length: usize,
        rows: &[u8],
        longest: u32,
    ) -> Result<Frame, BadFrame> {
        if width == 0 || height == 0 {
            return Err(BadFrame::Empty);
        }
        if width > SIDE_MAX || height > SIDE_MAX {
            return Err(BadFrame::TooLarge);
        }
        let (in_row, count) = (width as usize * 4, height as usize);
        let needed = row_length.checked_mul(count - 1).and_then(|n| n.checked_add(in_row));
        if row_length < in_row || needed.is_none_or(|needed| rows.len() < needed) {
            return Err(BadFrame::RowsTooShort);
        }
        if row_length.checked_mul(count).is_none_or(|most| rows.len() > most) {
            return Err(BadFrame::TooManyRows);
        }
        let (to_width, to_height) = fit_within(width, height, longest);
        let mut pixels = Vec::with_capacity(to_width as usize * to_height as usize * 4);
        for y in 0..to_height {
            let from_y = nearest(y, height, to_height);
            for x in 0..to_width {
                let at = from_y * row_length + nearest(x, width, to_width) * 4;
                pixels.extend_from_slice(&rows[at..at + 4]);
            }
        }
        Ok(Frame { width: to_width, height: to_height, layout, pixels })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn layout(&self) -> Layout {
        self.layout
    }

    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// The same picture with its longest side no longer than `longest`.
    /// Pure. Never enlarges. Takes the nearest pixel, which is fast and
    /// rough. [ASSUMED] Good enough for the first slice; a smoother method
    /// is chosen by looking at real screens.
    pub fn shrunk_to(&self, longest: u32) -> Cow<'_, Frame> {
        let (width, height) = fit_within(self.width, self.height, longest);
        if (width, height) == (self.width, self.height) {
            return Cow::Borrowed(self);
        }
        let mut pixels = Vec::with_capacity(width as usize * height as usize * 4);
        for y in 0..height {
            let from_y = nearest(y, self.height, height);
            for x in 0..width {
                let at = (from_y * self.width as usize + nearest(x, self.width, width)) * 4;
                pixels.extend_from_slice(&self.pixels[at..at + 4]);
            }
        }
        Cow::Owned(Frame { width, height, layout: self.layout, pixels })
    }
}

impl fmt::Debug for Frame {
    /// Never prints the picture itself.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Frame({}x{})", self.width, self.height)
    }
}

/// Which of `from` pixels along a side stands for pixel `at` of `to`. Pure.
fn nearest(at: u32, from: u32, to: u32) -> usize {
    (u64::from(at) * u64::from(from) / u64::from(to)) as usize
}

/// The size a `width` by `height` picture takes when its longest side must
/// fit in `longest`. Pure. Keeps the shape, never enlarges, never gives 0.
pub fn fit_within(width: u32, height: u32, longest: u32) -> (u32, u32) {
    let side = width.max(height);
    if side <= longest || longest == 0 {
        return (width, height);
    }
    let scale = |v: u32| ((u64::from(v) * u64::from(longest) / u64::from(side)) as u32).max(1);
    (scale(width), scale(height))
}

/// A frame as a JPEG picture, ready to send. In memory only.
#[derive(Clone, PartialEq, Eq)]
pub struct Jpeg(Vec<u8>);

impl Jpeg {
    /// Pure. Refuses bytes that do not start as a JPEG does.
    pub fn new(bytes: Vec<u8>) -> Option<Jpeg> {
        bytes.starts_with(&[0xFF, 0xD8]).then_some(Jpeg(bytes))
    }

    pub fn bytes(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for Jpeg {
    /// Never prints the picture itself.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Jpeg({} bytes)", self.0.len())
    }
}
