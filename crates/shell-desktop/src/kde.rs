//! KDE as the core's desktop (design 02, step 2b): the real screen and the
//! real pointer behind the three interfaces the practice desktop also
//! implements. Built only with the `capture` feature.

use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use sss_core::desk::PassedInput;
use sss_core::desktop::{Declined, Desktop, Hands, Opened, Screen, ScreenOver, Wanted, Withdrawal};
use sss_core::frame::Frame;
use sss_core::input::{InputEvent, Point, ScrollOwed, Shift};
use sss_core::tuning::{FRAME_LONGEST_SIDE, PART_LOOK_EVERY};

use crate::frames::{Ended, Frames};
use crate::portal::{Failure, Portal, Sharing};

/// The KDE desktop, reached through its portal.
pub struct KdeDesktop {
    portal: Arc<Portal>,
    kept: KeptShare,
}

/// Whether the share KDE grants is kept from one phone's session to the
/// next (open mode: design 05, row O7), and if so, where that stands.
enum KeptShare {
    /// Not kept: KDE is asked for every session (row K2).
    Never,
    /// To be kept, once KDE has been asked the one time.
    NotYetAsked,
    Share(Arc<Sharing>),
    /// It was kept and is gone. KDE is not asked again: nobody is there.
    Gone,
}

impl KdeDesktop {
    /// Reaches the portal and asks what it offers, so that a computer
    /// without one says so when the program starts, not at the first
    /// phone. With `keep`, the share KDE grants at the first opening is
    /// kept for every later one.
    pub fn reach(keep: bool) -> Result<KdeDesktop, Failure> {
        let portal = Portal::reach()?;
        portal.offered()?;
        let kept = if keep { KeptShare::NotYetAsked } else { KeptShare::Never };
        Ok(KdeDesktop { portal, kept })
    }

    /// Shows KDE's own dialog and waits for it.
    fn ask(&self, withdrawal: &Withdrawal) -> Result<(Sharing, OwnedFd), Declined> {
        let question = self.portal.prepare().map_err(Declined)?;
        let mut sharing = question.wait_for_answer(withdrawal).map_err(Declined)?;
        // If there is no handle, `sharing` is dropped here, which closes
        // the session again.
        let handle =
            sharing.take_frames_handle().ok_or_else(|| Declined("no frames were given".into()))?;
        Ok((sharing, handle))
    }

    /// The share and a handle to its frames: asked of KDE, or the one kept.
    fn share(&mut self, withdrawal: &Withdrawal) -> Result<(Arc<Sharing>, OwnedFd), Declined> {
        let gone = "the screen share this program started with has ended; start it again";
        match &self.kept {
            KeptShare::Never => {
                self.ask(withdrawal).map(|(sharing, handle)| (Arc::new(sharing), handle))
            }
            KeptShare::NotYetAsked => {
                let (sharing, handle) = self.ask(withdrawal)?;
                let sharing = Arc::new(sharing);
                self.kept = KeptShare::Share(sharing.clone());
                Ok((sharing, handle))
            }
            KeptShare::Share(sharing) => match sharing.frames_again() {
                Ok(handle) => Ok((sharing.clone(), handle)),
                Err(why) => {
                    self.kept = KeptShare::Gone;
                    Err(Declined(format!("{gone} ({why})")))
                }
            },
            KeptShare::Gone => Err(Declined(gone.into())),
        }
    }
}

impl Desktop for KdeDesktop {
    /// Shows KDE's own dialog, every time (row K2); or, where the share is
    /// kept, the first time only.
    fn open(&mut self, withdrawal: &Withdrawal) -> Result<Opened, Declined> {
        let (sharing, handle) = self.share(withdrawal)?;
        let frames = Frames::watch(handle, sharing.screen().stream);
        let (over, wanted) = (Over::default(), Wanted::new());
        let began = Instant::now();
        let kept = !matches!(self.kept, KeptShare::Never);
        let screen = KdeScreen { frames, over: over.clone(), wanted: wanted.clone(), began };
        let hands = KdeHands { sharing, kept, over, wanted, scroll_owed: ScrollOwed::new() };
        Ok(Opened { screen: Box::new(screen), hands: Box::new(hands) })
    }
}

/// Set once the session is over, by whichever of the screen and the hands
/// learns it first, so that the other stops too without waiting for KDE.
#[derive(Clone, Default)]
struct Over(Arc<AtomicBool>);

impl Over {
    fn set(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    fn is_set(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

struct KdeScreen {
    frames: Frames,
    over: Over,
    wanted: Wanted,
    /// When the frames were first waited for.
    began: Instant,
}

impl KdeScreen {
    fn end(&self, why: Option<String>) -> ScreenOver {
        self.over.set();
        ScreenOver(why)
    }
}

impl Screen for KdeScreen {
    /// The next picture: the part of the screen the phone wants, when a
    /// new frame has come or another part is wanted. A still screen sends
    /// no frames, so this waits as long as it takes, looking now and then
    /// whether the session is over (rows K6, K8) or another part is wanted
    /// (row V5). Frames that all had to be refused end it, with the
    /// reason: a phone shown nothing must not count as a live session.
    fn next_frame(&mut self) -> Result<Frame, ScreenOver> {
        loop {
            if self.over.is_set() {
                return Err(ScreenOver(None));
            }
            match self.frames.next(PART_LOOK_EVERY, self.wanted.get(), FRAME_LONGEST_SIDE) {
                Ok(Some(frame)) => return Ok(frame),
                Ok(None) if self.frames.none_usable(self.began.elapsed()) => {
                    let standing = self.frames.standing();
                    return Err(self.end(Some(format!("no frame could be used ({standing})"))));
                }
                Ok(None) => {}
                Err(Ended) => return Err(self.end(self.frames.failure())),
            }
        }
    }
}

struct KdeHands {
    sharing: Arc<Sharing>,
    /// Whether the share outlives this session (row O7).
    kept: bool,
    over: Over,
    wanted: Wanted,
    scroll_owed: ScrollOwed,
}

impl KdeHands {
    /// A point of the picture as a place on the shared screen, in the
    /// screen's own points. Always inside it: KDE refuses the far edge
    /// itself, and a share of 1 lands on the last point (row K3).
    fn place(&self, point: Point) -> (f64, f64) {
        let screen = self.sharing.screen();
        (f64::from(point.x.of(screen.width)), f64::from(point.y.of(screen.height)))
    }
}

impl Hands for KdeHands {
    /// Only a position inside the screen, or how far to scroll, and one
    /// of four kinds ever reaches KDE (row K9); the fifth, which part of
    /// the screen to show, stays in this program. Once the session is
    /// over there is nothing to apply an input to, and none is sent. A
    /// failure ends the session here too, so that inputs already on their
    /// way do not each wait for a desktop that has stopped answering.
    fn apply(&mut self, input: PassedInput) -> Result<(), String> {
        if self.over.is_set() {
            // The button is still let up, if that is what is asked: where
            // the share is kept, nothing else would let it up (rows K4,
            // O7). Whether the desktop took it is not asked: the session
            // is over either way.
            if matches!(input.event(), InputEvent::Release(_)) {
                let _ = self.sharing.left_button(false);
            }
            return Ok(());
        }
        let (point, button) = match input.event() {
            InputEvent::MoveTo(point) => (point, None),
            InputEvent::Press(point) => (point, Some(true)),
            InputEvent::Release(point) => (point, Some(false)),
            InputEvent::Scroll(shift) => return self.scroll(shift),
            InputEvent::Show(part) => {
                self.wanted.set(part);
                return Ok(());
            }
        };
        let (x, y) = self.place(point);
        let moved = self.sharing.move_to(x, y);
        // The button is let up even if the move failed: letting go
        // matters more than where. It is not pressed after a failed move:
        // a desktop that has stopped answering is not waited on twice.
        let used = match button {
            Some(true) if moved.is_err() => Ok(()),
            Some(down) => self.sharing.left_button(down),
            None => Ok(()),
        };
        self.ended_if_failed(moved.and(used))
    }

    /// Ends this session: its frames stop. The share itself is ended
    /// too, unless it is kept for the next phone.
    fn close(self: Box<Self>) -> Result<(), String> {
        self.over.set();
        if self.kept { Ok(()) } else { self.sharing.close_shared() }
    }
}

impl KdeHands {
    fn scroll(&mut self, shift: Shift) -> Result<(), String> {
        let screen = self.sharing.screen();
        let (across, down) = self.scroll_owed.take(shift, screen.width, screen.height);
        if (across, down) == (0, 0) {
            return Ok(());
        }
        let done = self.sharing.scroll(f64::from(across), f64::from(down));
        self.ended_if_failed(done)
    }

    fn ended_if_failed(&mut self, done: Result<(), String>) -> Result<(), String> {
        if done.is_err() {
            self.over.set();
        }
        done
    }
}
