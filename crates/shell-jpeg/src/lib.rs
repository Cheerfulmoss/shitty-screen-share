//! Turns a frame into a JPEG picture. A thin shell over the `jpeg-encoder`
//! library: it decides nothing.

use jpeg_encoder::{ColorType, Encoder};
use sss_core::frame::{Frame, Jpeg, Layout};

/// The frame as a JPEG at the given quality (1 to 100). Pure. `None` only
/// if the encoder fails, which a well-formed frame cannot cause.
pub fn encode(frame: &Frame, quality: u8) -> Option<Jpeg> {
    let colour = match frame.layout() {
        Layout::Rgbx => ColorType::Rgba,
        Layout::Bgrx => ColorType::Bgra,
    };
    let mut bytes = Vec::new();
    let encoder = Encoder::new(&mut bytes, quality);
    encoder
        .encode(
            frame.pixels(),
            frame.width() as u16,
            frame.height() as u16,
            colour,
        )
        .ok()?;
    Jpeg::new(bytes)
}
