//! The practice desktop: a card and a dot that stand in for KDE.

use sss_core::desktop::{Desktop, ScreenOver, Withdrawal};
use sss_core::input::{InputEvent, Point, ScrollOwed, Share};
use sss_practice::{Dot, HEIGHT, PracticeDesktop, WIDTH, colour_at, draw, moved, shown};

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

// Design 04: asked for a part, the practice screen gives that part of the
// card, cut at the card's own pixels: the left half is 480 by 540 and
// starts as the card starts. Until asked, it gives the whole card.
// BREAK: the practice screen ignores which part is asked for.
#[test]
fn the_practice_screen_gives_the_part_asked_for() {
    use sss_core::frame::Part;
    assert_eq!(shown(START), draw(START));
    let half = Part::new(0, 0, 5000, 10_000).unwrap();
    let asked = moved(START, InputEvent::Show(half));
    assert_eq!(asked, Dot { showing: Some(half), ..START });
    let given = shown(asked);
    assert_eq!((given.width(), given.height(), given.part()), (480, 540, half));
    assert_eq!(given.pixels()[..8], draw(START).pixels()[..8]);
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
