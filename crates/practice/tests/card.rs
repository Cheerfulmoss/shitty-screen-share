//! The practice desktop: a card and a dot that stand in for KDE.

use sss_core::desktop::{Desktop, ScreenOver, Withdrawal};
use sss_core::input::{InputEvent, Point, ScrollOwed, Share};
use sss_practice::{Dot, HEIGHT, PracticeDesktop, WIDTH, colour_at, draw, moved};

fn point(x: u16, y: u16) -> Point {
    Point { x: Share::new(x).unwrap(), y: Share::new(y).unwrap() }
}

const NO_DOT: Dot = Dot { x: 0, y: 0, down: false, scrolled: (0, 0), owed: ScrollOwed::new() };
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

// Design 03, row S2: fingers moving down the whole card scroll it, at a
// strength of 30 percent, 162 pixels: the grid line that was at the top is
// 162 further down, as a page that follows the fingers would be. The dot
// stays where it was. Half the card to the left as well: 144 the other way.
// BREAK: a scroll moves the dot, or moves the card the wrong way.
#[test]
fn a_scroll_moves_the_card_under_the_dot() {
    use sss_core::input::Shift;
    let scrolled = moved(START, InputEvent::Scroll(Shift::new(0, 10_000).unwrap()));
    assert_eq!(scrolled, Dot { scrolled: (0, -162), ..START });
    assert_eq!(colour_at(7, 0, START), colour_at(7, 162, scrolled));
    assert_ne!(colour_at(7, 0, scrolled), colour_at(7, 162, scrolled));
    let twice = moved(scrolled, InputEvent::Scroll(Shift::new(-5000, 10_000).unwrap()));
    assert_eq!(twice.scrolled, (144, -324));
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
    let frame = draw(up);
    assert_eq!((frame.width(), frame.height()), (WIDTH, HEIGHT));
    let at = ((50 * WIDTH + 100) * 4) as usize;
    assert_eq!(frame.pixels()[at..at + 4], [240, 140, 40, 255]);
}

// Row C3: once closed, the practice screen gives no more frames.
// BREAK: the screen keeps giving frames after the session is closed.
#[test]
fn a_closed_practice_desktop_gives_no_more_frames() {
    let mut opened = PracticeDesktop.open(&Withdrawal::new()).unwrap();
    assert_eq!(opened.screen.next_frame(), Ok(draw(START)));
    assert_eq!(opened.hands.close(), Ok(()));
    assert_eq!(opened.screen.next_frame(), Err(ScreenOver(None)));
}
