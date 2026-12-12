//! A practice desktop: a drawn test card in place of the real screen, and
//! a dot in place of the real pointer. It lets the whole path from phone
//! to pointer be tried without KDE. It touches nothing on the computer.

use std::sync::{Arc, Mutex};

use sss_core::desk::PassedInput;
use sss_core::desktop::{Declined, Desktop, Hands, Opened, Screen, ScreenOver, Withdrawal};
use sss_core::frame::{Frame, Layout, Part};
use sss_core::input::{InputEvent, ScrollOwed};
use sss_core::tuning::FRAME_LONGEST_SIDE;

/// The test card's size in pixels.
pub const WIDTH: u32 = 960;
pub const HEIGHT: u32 = 540;

/// Where the dot is and whether it is held down. `None` once closed.
type Shared = Arc<Mutex<Option<Dot>>>;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Dot {
    pub x: u32,
    pub y: u32,
    pub down: bool,
    /// How far the card's grid has been scrolled, across and down.
    pub scrolled: (i32, i32),
    /// What is left of the scrolls so far, less than one pixel each way.
    pub owed: ScrollOwed,
    /// Which part of the card the phone has asked to be shown.
    pub showing: Option<Part>,
}

#[derive(Debug, Default)]
pub struct PracticeDesktop;

impl Desktop for PracticeDesktop {
    /// Always says yes at once: there is nobody to ask.
    fn open(&mut self, _withdrawal: &Withdrawal) -> Result<Opened, Declined> {
        let dot = Dot { x: WIDTH / 2, y: HEIGHT / 2, down: false, ..Dot::default() };
        let shared: Shared = Arc::new(Mutex::new(Some(dot)));
        Ok(Opened {
            screen: Box::new(PracticeScreen(shared.clone())),
            hands: Box::new(PracticeHands(shared)),
        })
    }
}

struct PracticeScreen(Shared);

impl Screen for PracticeScreen {
    fn next_frame(&mut self) -> Result<Frame, ScreenOver> {
        let dot = self.0.lock().ok().and_then(|shared| *shared).ok_or(ScreenOver(None))?;
        Ok(shown(dot))
    }
}

struct PracticeHands(Shared);

impl Hands for PracticeHands {
    fn apply(&mut self, input: PassedInput) -> Result<(), String> {
        let mut shared = self.0.lock().map_err(|_| "the test card broke".to_owned())?;
        if let Some(dot) = shared.as_mut() {
            *dot = moved(*dot, input.event());
        }
        Ok(())
    }

    fn close(self: Box<Self>) -> Result<(), String> {
        let mut shared = self.0.lock().map_err(|_| "the test card broke".to_owned())?;
        *shared = None;
        Ok(())
    }
}

/// Where the dot is after one input. Pure.
pub fn moved(dot: Dot, event: InputEvent) -> Dot {
    let (point, down) = match event {
        InputEvent::MoveTo(point) => (point, dot.down),
        InputEvent::Press(point) => (point, true),
        InputEvent::Release(point) => (point, false),
        InputEvent::Scroll(shift) => {
            let mut owed = dot.owed;
            let (across, down) = owed.take(shift, WIDTH, HEIGHT);
            let scrolled = (dot.scrolled.0 + across, dot.scrolled.1 + down);
            return Dot { scrolled, owed, ..dot };
        }
        InputEvent::Show(part) => return Dot { showing: Some(part), ..dot },
    };
    Dot { x: point.x.of(WIDTH), y: point.y.of(HEIGHT), down, ..dot }
}

/// What the practice screen gives: the card, or the part of it asked for.
/// Pure. The card has no more pixels than it has, so a part is no sharper
/// than the whole; it is cut all the same, as a real screen's would be.
pub fn shown(dot: Dot) -> Frame {
    let card = draw(dot);
    match dot.showing {
        Some(part) => card.cut(part, FRAME_LONGEST_SIDE),
        None => card,
    }
}

/// The test card with the dot on it. Pure. A grid every 60 pixels, a white
/// cross through the dot, and a square at the dot that is orange when up
/// and green when held down. Scrolling moves the grid as a page would
/// move: scrolled down, its lines are further up.
pub fn draw(dot: Dot) -> Frame {
    let mut pixels = Vec::with_capacity((WIDTH * HEIGHT * 4) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            pixels.extend_from_slice(&colour_at(x, y, dot));
        }
    }
    Frame::new(WIDTH, HEIGHT, Layout::Rgbx, pixels).expect("the card's size is fixed and right")
}

/// The colour of one pixel of the card. Pure.
pub fn colour_at(x: u32, y: u32, dot: Dot) -> [u8; 4] {
    let near = |a: u32, b: u32, reach: u32| a.abs_diff(b) <= reach;
    if near(x, dot.x, 9) && near(y, dot.y, 9) {
        return if dot.down { [60, 200, 90, 255] } else { [240, 140, 40, 255] };
    }
    if x == dot.x || y == dot.y {
        return [255, 255, 255, 255];
    }
    let on_grid =
        |at: u32, scrolled: i32| (i64::from(at) + i64::from(scrolled)).rem_euclid(60) == 0;
    if on_grid(x, dot.scrolled.0) || on_grid(y, dot.scrolled.1) {
        return [90, 80, 110, 255];
    }
    [30, 26, 46, 255]
}
