//! Design 01, rows E3 and E4.

use sss_core::input::{BadInput, InputEvent, Point, ScrollOwed, Share, Shift, read};
use sss_core::tuning::SCROLL_STRENGTH_PERCENT;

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

// Design 03, row S2: the computer scrolls against the fingers. At a
// strength of 30 percent, on the owner's screen of 2259 by 1412 points:
//   fingers a fifth of the picture down: 0.2 * 1412 * 0.3 = 84.72 -> 84 up
//   fingers a tenth to the left:         0.1 * 2259 * 0.3 = 67.77 -> 67 right
//   the whole picture, right and up:     677.7 -> 677 left, 423.6 -> 423 down
// What is under one point is kept for the next scroll: 84.72 three times
// over is 84 (0.72 kept), 85 (0.44 kept), 85 (0.16 kept).
// BREAK: the content runs away from the fingers, or by the wrong amount.
#[test]
fn the_computer_scrolls_against_the_fingers() {
    assert_eq!(SCROLL_STRENGTH_PERCENT, 30, "the sums in this test are for 30");
    let once = |x: i16, y: i16| ScrollOwed::new().take(Shift::new(x, y).unwrap(), 2259, 1412);
    assert_eq!(once(0, 2000), (0, -84));
    assert_eq!(once(-1000, 0), (67, 0));
    assert_eq!(once(10_000, -10_000), (-677, 423));
    assert_eq!(once(0, 0), (0, 0));
    let mut owed = ScrollOwed::new();
    let fifth = Shift::new(0, 2000).unwrap();
    let thrice = [(); 3].map(|()| owed.take(fifth, 2259, 1412));
    assert_eq!(thrice, [(0, -84), (0, -85), (0, -85)]);
}

// Design 03, row S2: slow fingers still scroll. Each message here asks for
// 3 ten-thousandths of 1412 points at 30 percent, 0.127 of a point, which
// alone is no point at all; a hundred of them are 12.7 points, and 12 are
// scrolled. Turning back gives them back.
// BREAK: what is less than a point is thrown away, so a slow scroll is dead.
#[test]
fn a_slow_scroll_still_scrolls() {
    let mut owed = ScrollOwed::new();
    let slow = Shift::new(3, 3).unwrap();
    let down: i32 = (0..100).map(|_| owed.take(slow, 2259, 1412).1).sum();
    assert_eq!(down, -12);
    let back = Shift::new(-3, -3).unwrap();
    let up: i32 = (0..100).map(|_| owed.take(back, 2259, 1412).1).sum();
    assert_eq!(up, 12);
    assert_eq!(owed, ScrollOwed::new());
}
