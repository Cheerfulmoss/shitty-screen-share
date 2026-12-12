//! Design 01, "Picture": each frame is one JPEG.

use sss_core::frame::{Frame, Layout};
use sss_shell_jpeg::encode;

/// Reads the size a JPEG says it has, from its start-of-frame marker.
fn size_in(jpeg: &[u8]) -> (u16, u16) {
    let at = jpeg
        .windows(2)
        .position(|w| w == [0xFF, 0xC0])
        .expect("no frame marker");
    let be = |i: usize| u16::from_be_bytes([jpeg[at + i], jpeg[at + i + 1]]);
    (be(7), be(5))
}

// BREAK: width and height are handed to the encoder the wrong way round.
#[test]
fn the_jpeg_has_the_frames_size() {
    let frame = Frame::new(48, 16, Layout::Rgbx, vec![90; 48 * 16 * 4]).unwrap();
    let jpeg = encode(&frame, 70).unwrap();
    assert_eq!(&jpeg.bytes()[..2], [0xFF, 0xD8]);
    assert_eq!(&jpeg.bytes()[jpeg.bytes().len() - 2..], [0xFF, 0xD9]);
    assert_eq!(size_in(jpeg.bytes()), (48, 16));
}

// A frame that is all red in one layout is all blue in the other. The two
// must not give the same picture, and the same frame must give the same.
// BREAK: the layout is ignored and both are encoded as the same colours.
#[test]
fn the_layout_decides_which_byte_is_red() {
    let red_first: Vec<u8> = [255, 0, 0, 0].repeat(64);
    let as_rgbx = encode(
        &Frame::new(8, 8, Layout::Rgbx, red_first.clone()).unwrap(),
        70,
    );
    let as_bgrx = encode(
        &Frame::new(8, 8, Layout::Bgrx, red_first.clone()).unwrap(),
        70,
    );
    let again = encode(&Frame::new(8, 8, Layout::Rgbx, red_first).unwrap(), 70);
    assert_ne!(as_rgbx, as_bgrx);
    assert_eq!(as_rgbx, again);
}

// "Numbers": quality trades size for sharpness.
// BREAK: the quality asked for is not passed to the encoder.
#[test]
fn a_higher_quality_gives_a_larger_picture() {
    let noisy: Vec<u8> = (0..64u32 * 64 * 4)
        .map(|n| (n.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    let frame = Frame::new(64, 64, Layout::Rgbx, noisy).unwrap();
    let low = encode(&frame, 20).unwrap().bytes().len();
    let high = encode(&frame, 95).unwrap().bytes().len();
    assert!(
        high > low,
        "quality 95 gave {high} bytes, quality 20 gave {low}"
    );
}
