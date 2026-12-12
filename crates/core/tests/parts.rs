//! Design 04: parts of the screen.

use sss_core::desktop::Wanted;
use sss_core::frame::{Frame, Jpeg, Layout, Part};
use sss_core::input::{BadInput, InputEvent, read};
use sss_core::kept::{Given, Kept};
use sss_core::tuning::PART_SMALLEST;

fn part(left: u16, top: u16, right: u16, bottom: u16) -> Part {
    Part::new(left, top, right, bottom).unwrap()
}

// Row V1: a part lies inside the screen and measures at least 1 percent of
// it each way.
// BREAK: a part outside the screen, inside out, or of no size can be made.
#[test]
fn a_part_lies_inside_the_screen_and_has_a_size() {
    assert_eq!(PART_SMALLEST, 100);
    assert_eq!(Part::new(0, 0, 10_000, 10_000), Some(Part::WHOLE));
    assert_eq!(part(2500, 0, 2600, 100).edges(), [2500, 0, 2600, 100]);
    assert_eq!(Part::new(2500, 0, 2599, 100), None);
    assert_eq!(Part::new(0, 2500, 100, 2599), None);
    assert_eq!(Part::new(0, 0, 10_001, 10_000), None);
    assert_eq!(Part::new(0, 0, 10_000, 10_001), None);
    assert_eq!(Part::new(5000, 0, 4000, 10_000), None);
    assert_eq!(Part::new(0, 5000, 10_000, 5000), None);
    assert_eq!(Part::new(9950, 0, 10_000, 10_000), None);
}

// Row V4: where a part's edges land. On the owner's frames, 3840 by 2400:
//   the middle half each way: from 960 and 600, 1920 wide and 1200 high.
// Along 10 pixels, from a third to two thirds: 3.333 rounds down to 3 and
// 6.667 up to 7, so 4 pixels from the third. The last hundredth of 4
// pixels is the last pixel; the first hundredth is the first.
// BREAK: a part's far edge is rounded inwards, or it can have no pixels.
#[test]
fn a_parts_edges_land_on_whole_pixels_rounded_outwards() {
    assert_eq!(Part::WHOLE.of(3840, 2400), (0, 0, 3840, 2400));
    assert_eq!(part(2500, 2500, 7500, 7500).of(3840, 2400), (960, 600, 1920, 1200));
    assert_eq!(part(3333, 0, 6667, 10_000).of(10, 10), (3, 0, 4, 10));
    assert_eq!(part(9900, 9900, 10_000, 10_000).of(4, 4), (3, 3, 1, 1));
    assert_eq!(part(0, 0, 100, 100).of(4, 4), (0, 0, 1, 1));
    assert_eq!(part(0, 0, 100, 100).of(1, 1), (0, 0, 1, 1));
}

/// A 4 by 4 picture whose pixel at (x, y) is [x, y, 0, 255], in rows of 19
/// bytes, 3 of them unused.
fn rows() -> Vec<u8> {
    let row = |y: u8| (0..4).flat_map(move |x| [x, y, 0, 255]).chain([9, 9, 9]);
    (0..4).flat_map(row).collect()
}

// Rows V3 and V4: a part cut from a frame is those pixels and no others,
// and says which part it is. The right-hand bottom quarter of the 4 by 4
// picture is its pixels (2..4, 2..4); shrunk to a longest side of 1 it is
// the mean of them. Shrunk by less than half, the nearest pixel is taken.
// BREAK: a part is cut from the wrong place, or says it is the whole.
#[test]
fn a_part_is_cut_from_the_frames_own_pixels() {
    let quarter = part(5000, 5000, 10_000, 10_000);
    let cut = Frame::cut_from_rows((4, 4), Layout::Bgrx, 19, &rows(), quarter, 100).unwrap();
    assert_eq!((cut.width(), cut.height(), cut.part()), (2, 2, quarter));
    assert_eq!(cut.pixels(), [2, 2, 0, 255, 3, 2, 0, 255, 2, 3, 0, 255, 3, 3, 0, 255]);
    let small = Frame::cut_from_rows((4, 4), Layout::Bgrx, 19, &rows(), quarter, 1).unwrap();
    assert_eq!((small.width(), small.height()), (1, 1));
    // Shrunk to half or less, a pixel is the mean of four: 2, 3, 2 and 3
    // make two and a half, which is rounded up.
    assert_eq!(small.pixels(), [3, 3, 0, 255]);
    let whole = Frame::from_rows((4, 4), Layout::Bgrx, 19, &rows()).unwrap();
    assert_eq!(whole.part(), Part::WHOLE);
    assert_eq!(whole.cut(quarter, 100), cut);
    let strip = whole.cut(part(0, 2500, 10_000, 5000), 100);
    assert_eq!(strip.pixels(), [0, 1, 0, 255, 1, 1, 0, 255, 2, 1, 0, 255, 3, 1, 0, 255]);
    assert_eq!(whole.shrunk_to(2).part(), Part::WHOLE);
    let halved = [1, 1, 0, 255, 3, 1, 0, 255, 1, 3, 0, 255, 3, 3, 0, 255];
    assert_eq!(whole.shrunk_to(2).pixels(), halved);
    let nearest: Vec<u8> = whole.shrunk_to(3).pixels().chunks(4).map(|pixel| pixel[0]).collect();
    assert_eq!(nearest, [0, 1, 2, 0, 1, 2, 0, 1, 2]);
    assert_eq!(cut.shrunk_to(1).part(), quarter);
    // A cut keeps the order of the colours it was cut from.
    let other = Frame::from_rows((4, 4), Layout::Rgbx, 19, &rows()).unwrap();
    assert_eq!((cut.layout(), other.cut(quarter, 100).layout()), (Layout::Bgrx, Layout::Rgbx));
}

// Row V1. 0x09C4 is 2500, 0x1D4C is 7500, 0x2710 is 10000, 0x2711 is 10001.
// BREAK: the four edges are read in another order, or a wild part is taken.
#[test]
fn show_this_part_is_read_with_its_four_edges() {
    let show = [5, 0x09, 0xC4, 0, 0, 0x1D, 0x4C, 0x27, 0x10];
    assert_eq!(read(&show), Ok(InputEvent::Show(part(2500, 0, 7500, 10_000))));
    let past = [5, 0, 0, 0, 0, 0x27, 0x11, 0x27, 0x10];
    assert_eq!(read(&past), Err(BadInput::OutsideScreen));
    let inside_out = [5, 0x1D, 0x4C, 0, 0, 0x09, 0xC4, 0x27, 0x10];
    assert_eq!(read(&inside_out), Err(BadInput::OutsideScreen));
    assert_eq!(read(&[5, 0, 0, 0, 0]), Err(BadInput::Kind));
    assert_eq!(read(&[5, 0, 0, 0, 0, 0x27, 0x10, 0x27]), Err(BadInput::Length));
    assert_eq!(read(&[1, 0, 0, 0, 0, 0x27, 0x10, 0x27, 0x10]), Err(BadInput::Length));
}

// A picture of a part keeps saying which part.
// BREAK: a picture forgets which part of the screen it is.
#[test]
fn a_picture_knows_its_part() {
    let half = part(0, 0, 5000, 10_000);
    assert_eq!(Jpeg::of(half, vec![0xFF, 0xD8, 1]).unwrap().part(), half);
    assert_eq!(Jpeg::new(vec![0xFF, 0xD8, 1]).unwrap().part(), Part::WHOLE);
    assert_eq!(Jpeg::of(half, vec![1, 2, 3]), None);
}

// Row V5: a picture is due when a frame has come that was not given, and
// also when another part is wanted of a frame already given: a screen that
// is not changing sends no new one. Before any frame, nothing is due.
// BREAK: a phone that looks elsewhere on a still screen is sent nothing.
#[test]
fn another_part_of_the_same_frame_is_due() {
    let (half, mut given) = (part(0, 0, 5000, 10_000), Given::default());
    assert!(!given.due(0, Part::WHOLE));
    assert!(given.due(1, Part::WHOLE));
    assert!(!given.due(1, Part::WHOLE));
    assert!(given.due(1, half));
    assert!(!given.due(1, half));
    assert!(given.due(2, half));
    assert!(given.due(2, Part::WHOLE));
    assert!(!given.due(2, Part::WHOLE));
}

// Rows V4, V5 and K5: the newest frame is kept whole; a part is given when
// a frame has come or another part is wanted, once each; rows that do not
// fit their size, or have no layout, are refused and counted, and what was
// kept stays; a smaller frame after a larger one is kept as it is.
// BREAK: a still screen gives a part twice or never; a bad frame is kept.
#[test]
fn the_newest_frame_is_kept_and_parts_are_given_once() {
    let quarter = part(5000, 5000, 10_000, 10_000);
    let mut kept = Kept::default();
    assert_eq!(kept.take(Part::WHOLE, 100), None);
    kept.keep((4, 4), Some(Layout::Bgrx), 19, &mut rows());
    let whole = kept.take(Part::WHOLE, 100).unwrap();
    assert_eq!(whole, Frame::from_rows((4, 4), Layout::Bgrx, 19, &rows()).unwrap());
    assert_eq!(kept.take(Part::WHOLE, 100), None);
    assert_eq!(kept.take(quarter, 100), Some(whole.cut(quarter, 100)));
    assert_eq!(kept.take(quarter, 100), None);
    kept.keep((4, 4), Some(Layout::Bgrx), 19, &mut vec![0; 40]);
    kept.keep((4, 4), None, 19, &mut rows());
    kept.refuse();
    assert_eq!((kept.came(), kept.refused()), (1, 3));
    assert_eq!(kept.take(quarter, 100), None);
    assert_eq!(kept.take(Part::WHOLE, 100), Some(whole));
    kept.keep((1, 1), Some(Layout::Rgbx), 4, &mut vec![7, 8, 9, 255]);
    let small = kept.take(Part::WHOLE, 100).unwrap();
    assert_eq!((small.width(), small.height(), small.pixels()), (1, 1, &[7, 8, 9, 255][..]));
}

// Row V5: the hands, which are told which part is wanted, and the screen,
// which cuts it, hold copies of one and the same wish; until told, the
// whole screen is wanted.
// BREAK: the screen never learns which part the phone asked for.
#[test]
fn what_is_wanted_is_seen_by_every_copy() {
    let told = Wanted::new();
    let cutting = told.clone();
    assert_eq!(cutting.get(), Part::WHOLE);
    told.set(part(0, 0, 5000, 10_000));
    assert_eq!(cutting.get(), part(0, 0, 5000, 10_000));
    assert_eq!(Wanted::default().get(), Part::WHOLE);
}
