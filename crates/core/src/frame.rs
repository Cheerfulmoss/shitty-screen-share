//! The screen as it passes through (law L5, rows F1 to F3). Nothing here
//! can be written to disk: the file module takes none of these types.

use std::borrow::Cow;
use std::fmt;

use crate::input::Share;
use crate::tuning::PART_SMALLEST;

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
    part: Part,
    pixels: Vec<u8>,
}

/// A part of the screen: its four edges, as shares of the whole in
/// ten-thousandths. One that lies outside the screen, or is thinner than
/// the smallest part allowed, cannot be made (design 04, row V1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    left: u16,
    top: u16,
    right: u16,
    bottom: u16,
}

impl Part {
    /// The screen from edge to edge.
    pub const WHOLE: Part = Part { left: 0, top: 0, right: Share::WHOLE, bottom: Share::WHOLE };

    /// Pure.
    pub fn new(left: u16, top: u16, right: u16, bottom: u16) -> Option<Part> {
        let fits = |near: u16, far: u16| {
            far <= Share::WHOLE && far.checked_sub(near).is_some_and(|size| size >= PART_SMALLEST)
        };
        (fits(left, right) && fits(top, bottom)).then_some(Part { left, top, right, bottom })
    }

    /// Left, top, right, bottom.
    pub fn edges(self) -> [u16; 4] {
        [self.left, self.top, self.right, self.bottom]
    }

    /// The pixels this part covers of a picture `width` by `height`: where
    /// it starts, across and down, and how wide and high it is. Pure. The
    /// near edges are rounded down and the far ones up, so nothing asked
    /// for is left out; of a picture that has pixels, a part has at least
    /// one each way (row V4).
    pub fn of(self, width: u32, height: u32) -> (u32, u32, u32, u32) {
        let whole = u64::from(Share::WHOLE);
        // The far edge is past the near one and rounded up, so on any
        // side that has pixels at all there is at least one between them.
        let along = |near: u16, far: u16, length: u32| {
            let from = (u64::from(near) * u64::from(length) / whole) as u32;
            let to = (u64::from(far) * u64::from(length)).div_ceil(whole) as u32;
            (from, to - from)
        };
        let (left, wide) = along(self.left, self.right, width);
        let (top, high) = along(self.top, self.bottom, height);
        (left, top, wide, high)
    }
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
        Ok(Frame { width, height, layout, part: Part::WHOLE, pixels })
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
        Frame::cut_from_rows(size, layout, row_length, rows, Part::WHOLE, SIDE_MAX)
    }

    /// As `from_rows`, but the frame made is only `part` of the picture
    /// (design 04, row V4), with its longest side no longer than
    /// `longest`, shrunk as `shrunk_to` shrinks.
    pub fn cut_from_rows(
        size: (u32, u32),
        layout: Layout,
        row_length: usize,
        rows: &[u8],
        part: Part,
        longest: u32,
    ) -> Result<Frame, BadFrame> {
        rows_fit(size, row_length, rows.len())?;
        let (left, top, wide, high) = part.of(size.0, size.1);
        let (width, height) = fit_within(wide, high, longest);
        let pixels = sampled(rows, row_length, (left, top, wide, high), (width, height));
        Ok(Frame { width, height, layout, part, pixels })
    }

    /// Only `part` of this picture, its longest side no longer than
    /// `longest`. Pure. Meant for a whole picture: the part is counted in
    /// shares of this one.
    pub fn cut(&self, part: Part, longest: u32) -> Frame {
        let size = (self.width, self.height);
        let row = self.width as usize * 4;
        Frame::cut_from_rows(size, self.layout, row, &self.pixels, part, longest)
            .expect("a frame's own pixels fit its own size")
    }

    /// Which part of the screen this picture is.
    pub fn part(&self) -> Part {
        self.part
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
    /// Pure. Never enlarges. Shrunk to half or less, each pixel is the
    /// mean of four neighbours, which keeps small text readable and makes
    /// a smaller JPEG; shrunk by less, it is the nearest pixel.
    pub fn shrunk_to(&self, longest: u32) -> Cow<'_, Frame> {
        let (width, height) = fit_within(self.width, self.height, longest);
        if (width, height) == (self.width, self.height) {
            return Cow::Borrowed(self);
        }
        let from = (0, 0, self.width, self.height);
        let pixels = sampled(&self.pixels, self.width as usize * 4, from, (width, height));
        Cow::Owned(Frame { width, height, layout: self.layout, part: self.part, pixels })
    }
}

/// The pixels of a picture `to` wide and high, taken from the part `from`
/// (left, top, width, height) of rows `row_length` bytes long. Where the
/// part is at least twice the size both ways, each pixel is the mean of
/// the nearest and its three neighbours right and below, which are then
/// always inside the part; otherwise it is the nearest alone.
fn sampled(rows: &[u8], row_length: usize, from: (u32, u32, u32, u32), to: (u32, u32)) -> Vec<u8> {
    let ((left, top, wide, high), (width, height)) = (from, to);
    let mean = wide >= 2 * width && high >= 2 * height;
    let columns: Vec<usize> =
        (0..width).map(|x| (left as usize + nearest(x, wide, width)) * 4).collect();
    let mut pixels = vec![0u8; width as usize * height as usize * 4];
    for (y, row) in pixels.chunks_exact_mut(width as usize * 4).enumerate() {
        let upper = (top as usize + nearest(y as u32, high, height)) * row_length;
        for (pixel, &column) in row.as_chunks_mut::<4>().0.iter_mut().zip(&columns) {
            let at = upper + column;
            if mean {
                let below = at + row_length;
                for byte in 0..4 {
                    let sum = u16::from(rows[at + byte])
                        + u16::from(rows[at + 4 + byte])
                        + u16::from(rows[below + byte])
                        + u16::from(rows[below + 4 + byte]);
                    pixel[byte] = ((sum + 2) / 4) as u8;
                }
            } else {
                pixel.copy_from_slice(&rows[at..at + 4]);
            }
        }
    }
    pixels
}

impl fmt::Debug for Frame {
    /// Never prints the picture itself.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Frame({}x{})", self.width, self.height)
    }
}

/// Whether `given` bytes can be the rows of a picture of `size`, each row
/// `row_length` bytes long. Pure. See `Frame::from_rows`.
pub fn rows_fit(size: (u32, u32), row_length: usize, given: usize) -> Result<(), BadFrame> {
    let (width, height) = size;
    if width == 0 || height == 0 {
        return Err(BadFrame::Empty);
    }
    if width > SIDE_MAX || height > SIDE_MAX {
        return Err(BadFrame::TooLarge);
    }
    let (in_row, count) = (width as usize * 4, height as usize);
    let needed = row_length.checked_mul(count - 1).and_then(|n| n.checked_add(in_row));
    if row_length < in_row || needed.is_none_or(|needed| given < needed) {
        return Err(BadFrame::RowsTooShort);
    }
    if row_length.checked_mul(count).is_none_or(|most| given > most) {
        return Err(BadFrame::TooManyRows);
    }
    Ok(())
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

/// A frame as a JPEG picture, ready to send, with the part of the screen
/// it shows. In memory only.
#[derive(Clone, PartialEq, Eq)]
pub struct Jpeg {
    bytes: Vec<u8>,
    part: Part,
}

impl Jpeg {
    /// A picture of the whole screen. Pure. Refuses bytes that do not
    /// start as a JPEG does.
    pub fn new(bytes: Vec<u8>) -> Option<Jpeg> {
        Jpeg::of(Part::WHOLE, bytes)
    }

    /// A picture of `part` of the screen. Pure. Refuses as `new` does.
    pub fn of(part: Part, bytes: Vec<u8>) -> Option<Jpeg> {
        bytes.starts_with(&[0xFF, 0xD8]).then_some(Jpeg { bytes, part })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn part(&self) -> Part {
        self.part
    }
}

impl fmt::Debug for Jpeg {
    /// Never prints the picture itself.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Jpeg({} bytes)", self.bytes.len())
    }
}
