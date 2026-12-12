//! Design 01, rows E3 and E4.

use sss_core::input::{BadInput, InputEvent, Point, Share, read};

fn point(x: u16, y: u16) -> Point {
    Point {
        x: Share::new(x).unwrap(),
        y: Share::new(y).unwrap(),
    }
}

// Row E3. 0x1388 is 5000 and 0x09C4 is 2500.
// BREAK: x and y are read the wrong way round, or little-endian.
#[test]
fn the_three_kinds_are_read_with_their_position() {
    assert_eq!(
        read(&[1, 0x13, 0x88, 0x09, 0xC4]),
        Ok(InputEvent::MoveTo(point(5000, 2500)))
    );
    assert_eq!(
        read(&[2, 0x00, 0x00, 0x27, 0x10]),
        Ok(InputEvent::Press(point(0, 10_000)))
    );
    assert_eq!(
        read(&[3, 0x27, 0x10, 0x00, 0x00]),
        Ok(InputEvent::Release(point(10_000, 0)))
    );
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
    assert_eq!(read(&[4, 0, 0, 0, 0]), Err(BadInput::Kind));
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
    assert_eq!(
        read(&[1, 0xFF, 0xFF, 0xFF, 0xFF]),
        Err(BadInput::OutsideScreen)
    );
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
