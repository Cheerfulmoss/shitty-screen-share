//! Design 01, rows E3 and E4.

use sss_core::input::{BadInput, InputEvent, Point, Share, Shift, read};

fn point(x: u16, y: u16) -> Point {
    Point { x: Share::new(x).unwrap(), y: Share::new(y).unwrap() }
}

// Row E3. 0x1388 is 5000 and 0x09C4 is 2500.
// BREAK: x and y are read the wrong way round, or little-endian.
#[test]
fn the_three_kinds_are_read_with_their_position() {
    assert_eq!(read(&[1, 0x13, 0x88, 0x09, 0xC4]), Ok(InputEvent::MoveTo(point(5000, 2500))));
    assert_eq!(read(&[2, 0x00, 0x00, 0x27, 0x10]), Ok(InputEvent::Press(point(0, 10_000))));
    assert_eq!(read(&[3, 0x27, 0x10, 0x00, 0x00]), Ok(InputEvent::Release(point(10_000, 0))));
}

// Row E3.
// BREAK: a message of the wrong length is read anyway.
#[test]
fn any_other_length_is_refused() {
    assert_eq!(read(&[]), Err(BadInput::Length));
    assert_eq!(read(&[1, 0, 0, 0]), Err(BadInput::Length));
    assert_eq!(read(&[1, 0, 0, 0, 0, 0]), Err(BadInput::Length));
}

// Row E3.
// BREAK: an unknown kind is taken for a move.
#[test]
fn any_other_kind_is_refused() {
    assert_eq!(read(&[0, 0, 0, 0, 0]), Err(BadInput::Kind));
    assert_eq!(read(&[5, 0, 0, 0, 0]), Err(BadInput::Kind));
    assert_eq!(read(&[255, 0, 0, 0, 0]), Err(BadInput::Kind));
}

// Row E4. 0x2711 is 10001, one past the far edge.
// BREAK: the range check on a share is dropped or off by one.
#[test]
fn a_position_outside_the_screen_cannot_be_made() {
    assert_eq!(Share::new(10_001), None);
    assert!(Share::new(10_000).is_some());
    assert_eq!(read(&[1, 0x27, 0x11, 0, 0]), Err(BadInput::OutsideScreen));
    assert_eq!(read(&[1, 0, 0, 0x27, 0x11]), Err(BadInput::OutsideScreen));
    assert_eq!(read(&[1, 0xFF, 0xFF, 0xFF, 0xFF]), Err(BadInput::OutsideScreen));
}

// Row E4: where a share lands. Along 1920 pixels the last pixel is 1919.
//   0     -> 0
//   10000 -> 1919
//   5000  -> (5000 * 1919 + 5000) / 10000 = 9,600,000 / 10000 = 960
//   3333 of 4 pixels -> (3333 * 3 + 5000) / 10000 = 14,999 / 10000 = 1
//   3334 of 4 pixels -> (3334 * 3 + 5000) / 10000 = 15,002 / 10000 = 1
//   5000 of 4 pixels -> (5000 * 3 + 5000) / 10000 = 2
// BREAK: the far edge lands one pixel past the screen (length, not length - 1).
#[test]
fn a_share_lands_on_the_nearest_pixel_inside_the_screen() {
    let at = |v: u16, length: u32| Share::new(v).unwrap().of(length);
    assert_eq!(at(0, 1920), 0);
    assert_eq!(at(10_000, 1920), 1919);
    assert_eq!(at(5_000, 1920), 960);
    assert_eq!(at(3_333, 4), 1);
    assert_eq!(at(3_334, 4), 1);
    assert_eq!(at(5_000, 4), 2);
    assert_eq!(at(10_000, 1), 0);
    assert_eq!(at(10_000, 0), 0);
}

// Design 03, row S1. 0xFC18 is -1000 and 0x07D0 is 2000; 0x2711 is 10001
// and 0xD8EF is -10001, each one past what fingers can move.
// BREAK: a scroll is read unsigned, or one outside the range is taken.
#[test]
fn a_scroll_is_read_with_its_signed_movement() {
    let scroll = |x: i16, y: i16| Ok(InputEvent::Scroll(Shift::new(x, y).unwrap()));
    assert_eq!(read(&[4, 0xFC, 0x18, 0x07, 0xD0]), scroll(-1000, 2000));
    assert_eq!(read(&[4, 0x27, 0x10, 0xD8, 0xF0]), scroll(10_000, -10_000));
    assert_eq!(read(&[4, 0x27, 0x11, 0, 0]), Err(BadInput::OutsideScreen));
    assert_eq!(read(&[4, 0, 0, 0xD8, 0xEF]), Err(BadInput::OutsideScreen));
    assert_eq!(read(&[4, 0x80, 0x00, 0, 0]), Err(BadInput::OutsideScreen));
    assert_eq!(Shift::new(10_001, 0), None);
    assert_eq!(Shift::new(0, i16::MIN), None);
}

// Design 03, row S2: the computer scrolls against the fingers, by the same
// share of the screen's points. On the owner's screen, 2259 by 1412:
//   fingers a fifth of the picture down: -(2000 * 1412) / 10000 = -282.4 -> -282
//   fingers a tenth to the left:         +(1000 * 2259) / 10000 = 225.9 -> 226
//   the whole picture, right and up:     -2259 across, 1412 down
//   half a point rounds away from nothing: 1 of 5000 -> 0.5 -> 1; 1 of 4999 -> 0
// BREAK: the content runs away from the fingers, or by the wrong amount.
#[test]
fn the_computer_scrolls_against_the_fingers() {
    let scroll = |x: i16, y: i16, w: u32, h: u32| Shift::new(x, y).unwrap().scroll_of(w, h);
    assert_eq!(scroll(0, 2000, 2259, 1412), (0, -282));
    assert_eq!(scroll(-1000, 0, 2259, 1412), (226, 0));
    assert_eq!(scroll(10_000, -10_000, 2259, 1412), (-2259, 1412));
    assert_eq!(scroll(-1, 1, 5000, 5000), (1, -1));
    assert_eq!(scroll(-1, 1, 4999, 4999), (0, 0));
    assert_eq!(scroll(0, 0, 2259, 1412), (0, 0));
}
