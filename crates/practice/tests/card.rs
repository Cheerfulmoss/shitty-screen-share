//! The practice desktop: a card and a dot that stand in for KDE.

use sss_core::desktop::{Desktop, ScreenOver, Withdrawal};
use sss_core::input::{InputEvent, Point, ScrollOwed, Share};
use sss_practice::{Dot, FINE, HEIGHT, PracticeDesktop, WIDTH, colour_at, draw, moved, shown};

fn point(x: u16, y: u16) -> Point {
    Point { x: Share::new(x).unwrap(), y: Share::new(y).unwrap() }
}

const NO_DOT: Dot =
    Dot { x: 0, y: 0, down: false, scrolled: (0, 0), owed: ScrollOwed::new(), showing: None };
const START: Dot = Dot { x: 480, y: 270, down: false, ..NO_DOT };

// 2500 across 960 pixels: (2500 * 959 + 5000) / 10000 = 240.
// 7500 down 540 pixels: (7500 * 539 + 5000) / 10000 = 404.
// BREAK: the dot's x is worked out from the height, or press does not hold.
#[test]
fn the_dot_follows_the_input() {
    let pressed = moved(START, InputEvent::Press(point(2500, 7500)));
    assert_eq!(pressed, Dot { x: 240, y: 404, down: true, ..NO_DOT });
    let dragged = moved(pressed, InputEvent::MoveTo(point(10_000, 0)));
    assert_eq!(dragged, Dot { x: 959, y: 0, down: true, ..NO_DOT });
    let released = moved(dragged, InputEvent::Release(point(0, 10_000)));
    assert_eq!(released, Dot { x: 0, y: 539, down: false, ..NO_DOT });
}

// Design 03, row S2: fingers moving down a tenth of the card scroll it 54
// pixels: the grid line that was at the top is 54 further down, as a page
// that follows the fingers would be. The dot stays where it was.
// BREAK: a scroll moves the dot, or moves the card the wrong way.
#[test]
fn a_scroll_moves_the_card_under_the_dot() {
    use sss_core::input::Shift;
    let scrolled = moved(START, InputEvent::Scroll(Shift::new(0, 1000).unwrap()));
    assert_eq!(scrolled, Dot { scrolled: (0, -54), ..START });
    assert_eq!(colour_at(7, 0, START), colour_at(7, 54, scrolled));
    assert_ne!(colour_at(7, 0, scrolled), colour_at(7, 54, scrolled));
    let twice = moved(scrolled, InputEvent::Scroll(Shift::new(-500, 1000).unwrap()));
    assert_eq!(twice.scrolled, (48, -108));
}

// Design 04: the card is drawn 1920 by 1080, more than the 1600 that are
// sent of a whole screen. Whole, it is sent shrunk to 1600 by 900; asked
// for its left half, the practice screen gives that half at the card's own
// pixels, 960 by 1080, which is more of them for the same place than the
// 800 the whole gave it. That is what makes a zoomed picture sharper.
// BREAK: the practice screen ignores which part is asked for.
#[test]
fn the_practice_screen_gives_the_part_asked_for() {
    use sss_core::frame::Part;
    let whole = shown(START);
    assert_eq!((whole.width(), whole.height(), whole.part()), (1600, 900, Part::WHOLE));
    let half = Part::new(0, 0, 5000, 10_000).unwrap();
    let asked = moved(START, InputEvent::Show(half));
    assert_eq!(asked, Dot { showing: Some(half), ..START });
    let given = shown(asked);
    assert_eq!((given.width(), given.height(), given.part()), (960, 1080, half));
    assert_eq!(given.pixels()[..16], draw(START).pixels()[..16]);
    assert_eq!(given, draw(START).cut(half, 1600));
}

// BREAK: the dot is drawn the same whether held down or not.
#[test]
fn the_card_shows_where_the_dot_is_and_whether_it_is_down() {
    let up = Dot { x: 100, y: 50, down: false, ..NO_DOT };
    let down = Dot { down: true, ..up };
    assert_eq!(colour_at(100, 50, up), [240, 140, 40, 255]);
    assert_eq!(colour_at(100, 50, down), [60, 200, 90, 255]);
    assert_eq!(colour_at(100, 300, up), [255, 255, 255, 255]);
    assert_eq!(colour_at(301, 301, up), [30, 26, 46, 255]);
    // The card is drawn with twice as many pixels each way as it has
    // units, so the dot's unit (100, 50) is at pixel (200, 100); and one
    // pixel in every 60 each way is a hairline, here at (1, 0).
    let frame = draw(up);
    assert_eq!((frame.width(), frame.height()), (WIDTH * FINE, HEIGHT * FINE));
    let at = ((100 * WIDTH * FINE + 200) * 4) as usize;
    assert_eq!(frame.pixels()[at..at + 4], [240, 140, 40, 255]);
    assert_eq!(frame.pixels()[4..8], [70, 62, 88, 255]);
}

// Row C3: once closed, the practice screen gives no more frames.
// BREAK: the screen keeps giving frames after the session is closed.
#[test]
fn a_closed_practice_desktop_gives_no_more_frames() {
    let mut opened = PracticeDesktop.open(&Withdrawal::new()).unwrap();
    assert_eq!(opened.screen.next_frame(), Ok(shown(START)));
    assert_eq!(opened.hands.close(), Ok(()));
    assert_eq!(opened.screen.next_frame(), Err(ScreenOver(None)));
}
