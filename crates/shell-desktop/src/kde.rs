//! KDE as the core's desktop (design 02, step 2b): the real screen and the
//! real pointer behind the three interfaces the practice desktop also
//! implements. Built only with the `capture` feature.

use sss_core::desk::PassedInput;
use sss_core::desktop::{Declined, Desktop, Hands, Opened, Screen, Withdrawal};
use sss_core::frame::Frame;
use sss_core::input::{InputEvent, Point};
use sss_core::tuning::STILL_SCREEN_WAIT;

use crate::frames::{Ended, Frames};
use crate::portal::{Failure, Portal, Sharing};

/// The KDE desktop, reached through its portal.
#[derive(Debug, Default)]
pub struct KdeDesktop;

impl Desktop for KdeDesktop {
    /// Shows KDE's own dialog, every time (row K2), and waits for it.
    fn open(&mut self, withdrawal: &Withdrawal) -> Result<Opened, Declined> {
        let portal = Portal::reach().map_err(Declined)?;
        let question = portal.prepare().map_err(Declined)?;
        let mut sharing = question.wait_for_answer(withdrawal).map_err(Declined)?;
        // If there is no handle, `sharing` is dropped here, which closes
        // the session again.
        let handle =
            sharing.take_frames_handle().ok_or_else(|| Declined("no frames were given".into()))?;
        let frames = Frames::watch(handle, sharing.screen().stream);
        Ok(Opened {
            screen: Box::new(KdeScreen(frames)),
            hands: Box::new(KdeHands { sharing, told: false }),
        })
    }
}

struct KdeScreen(Frames);

impl Screen for KdeScreen {
    /// The next frame. A still screen sends none, so this waits as long as
    /// it takes; it ends when the session does (row K8).
    fn next_frame(&mut self) -> Option<Frame> {
        loop {
            match self.0.next(STILL_SCREEN_WAIT) {
                Ok(Some(frame)) => return Some(frame),
                Ok(None) => {}
                Err(Ended) => return None,
            }
        }
    }
}

struct KdeHands {
    sharing: Sharing,
    /// Whether a failure has been told already. KDE says nothing when a
    /// move does not take, so a failure here is a refusal worth telling,
    /// once, not on every move.
    told: bool,
}

impl KdeHands {
    /// A point of the picture as a place on the shared screen, in the
    /// screen's own points. Always inside it: KDE refuses the far edge
    /// itself, and a share of 1 lands on the last point (row K3).
    fn place(&self, point: Point) -> (f64, f64) {
        let screen = self.sharing.screen();
        (f64::from(point.x.of(screen.width)), f64::from(point.y.of(screen.height)))
    }

    fn done(&mut self, result: Result<(), Failure>) {
        if let Err(why) = result
            && !std::mem::replace(&mut self.told, true)
        {
            eprintln!("KDE refused an input: {why}");
        }
    }
}

impl Hands for KdeHands {
    /// Only a position inside the screen and one of three kinds ever
    /// reaches KDE (row K9).
    fn apply(&mut self, input: PassedInput) {
        let (point, button) = match input.event() {
            InputEvent::MoveTo(point) => (point, None),
            InputEvent::Press(point) => (point, Some(true)),
            InputEvent::Release(point) => (point, Some(false)),
        };
        let (x, y) = self.place(point);
        let moved = self.sharing.move_to(x, y);
        self.done(moved);
        if let Some(down) = button {
            let pressed = self.sharing.left_button(down);
            self.done(pressed);
        }
    }

    fn close(self: Box<Self>) {
        if let Err(why) = self.sharing.close() {
            eprintln!(
                "Closing the screen share: {why}. Quit this program to be sure it has ended."
            );
        }
    }
}
