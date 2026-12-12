//! The conversation with the desktop's portal (design 02, rows K1, K2, K7).

use std::future::poll_fn;
use std::os::fd::OwnedFd;
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::Poll;
use std::time::Duration;

use ashpd::desktop::remote_desktop::{DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions};
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};
use ashpd::desktop::{PersistMode, Session};
use async_io::{Timer, block_on};
use sss_core::desktop::{SharedScreen, usable_answer};

/// The left mouse button, as Linux numbers it (BTN_LEFT).
const LEFT_BUTTON: i32 = 0x110;
/// How often a waiting question looks whether it has been withdrawn.
const LOOK_FOR_WITHDRAWAL: Duration = Duration::from_millis(100);

/// A failure, in words for the person at the computer.
pub type Failure = String;

fn failed(doing: &str, why: impl std::fmt::Display) -> Failure {
    format!("{doing}: {why}")
}

/// The portal, reached.
pub struct Portal {
    remote: RemoteDesktop,
    cast: Screencast,
}

/// What the portal says it can do, of the things this program needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offered {
    pub remote_control_version: u32,
    pub screen_sharing_version: u32,
    pub pointer: bool,
    pub pointer_drawn_in: bool,
    pub whole_screens: bool,
}

impl Portal {
    pub fn reach() -> Result<Arc<Portal>, Failure> {
        let remote =
            block_on(RemoteDesktop::new()).map_err(|e| failed("reaching the portal", e))?;
        let cast = block_on(Screencast::new()).map_err(|e| failed("reaching the portal", e))?;
        Ok(Arc::new(Portal { remote, cast }))
    }

    /// Asks the portal what it offers. A real question with a real answer:
    /// it fails when there is no portal, where the versions alone do not.
    pub fn offered(&self) -> Result<Offered, Failure> {
        let asking = |e| failed("asking the portal what it offers", e);
        let devices = block_on(self.remote.available_device_types()).map_err(asking)?;
        let cursors = block_on(self.cast.available_cursor_modes()).map_err(asking)?;
        let sources = block_on(self.cast.available_source_types()).map_err(asking)?;
        Ok(Offered {
            remote_control_version: self.remote.version(),
            screen_sharing_version: self.cast.version(),
            pointer: devices.contains(DeviceType::POINTER),
            pointer_drawn_in: cursors.contains(CursorMode::EMBEDDED),
            whole_screens: sources.contains(SourceType::MONITOR),
        })
    }

    /// Prepares the question: one screen with the pointer drawn in, and
    /// the pointer only (row K1); nothing remembered (row K2). The person
    /// is not asked until `wait_for_answer`.
    pub fn prepare(self: &Arc<Portal>) -> Result<Question, Failure> {
        let session = block_on(self.remote.create_session(Default::default()))
            .map_err(|e| failed("opening a session", e))?;
        let question = Question {
            portal: self.clone(),
            session: Arc::new(session),
            withdrawn: Arc::new(AtomicBool::new(false)),
        };
        // From here on a failure closes the session it leaves behind.
        match question.choose() {
            Ok(()) => Ok(question),
            Err(why) => {
                let _ = block_on(question.session.close());
                Err(why)
            }
        }
    }
}

/// A question ready to be put to the person at the computer.
pub struct Question {
    portal: Arc<Portal>,
    session: Arc<Session<RemoteDesktop>>,
    withdrawn: Arc<AtomicBool>,
}

/// Takes a question back, from another thread, while it waits for its
/// answer (row K7).
pub struct Withdrawer {
    session: Arc<Session<RemoteDesktop>>,
    withdrawn: Arc<AtomicBool>,
}

impl Withdrawer {
    /// Closes the session, which takes the desktop's dialog away. The
    /// waiting `wait_for_answer` gives up at once, whatever the desktop
    /// does about it.
    pub fn withdraw(&self) -> Result<(), Failure> {
        self.withdrawn.store(true, Ordering::SeqCst);
        block_on(self.session.close()).map_err(|e| failed("withdrawing the question", e))
    }
}

impl Question {
    fn choose(&self) -> Result<(), Failure> {
        let devices = SelectDevicesOptions::default()
            .set_devices(DeviceType::POINTER)
            .set_persist_mode(PersistMode::DoNot);
        block_on(self.portal.remote.select_devices(&self.session, devices))
            .and_then(|request| request.response())
            .map_err(|e| failed("asking for the pointer", e))?;
        let sources = SelectSourcesOptions::default()
            .set_cursor_mode(CursorMode::EMBEDDED)
            .set_sources(SourceType::MONITOR)
            .set_multiple(false)
            .set_persist_mode(PersistMode::DoNot);
        block_on(self.portal.cast.select_sources(&self.session, sources))
            .and_then(|request| request.response())
            .map_err(|e| failed("asking for a screen", e))
    }

    pub fn withdrawer(&self) -> Withdrawer {
        Withdrawer { session: self.session.clone(), withdrawn: self.withdrawn.clone() }
    }

    /// Shows the desktop's own dialog and waits for the person's answer,
    /// or for the question to be withdrawn. Whatever goes wrong after the
    /// person has said yes, the session is closed again before this
    /// returns: nothing stays shared behind a failure.
    pub fn wait_for_answer(self) -> Result<Sharing, Failure> {
        let (screen, frames) = match self.answer() {
            Ok(usable) => usable,
            Err(why) => {
                let _ = block_on(self.session.close());
                return Err(why);
            }
        };
        Ok(Sharing {
            portal: self.portal,
            session: self.session,
            screen,
            frames: Some(frames),
            open: true,
        })
    }

    fn answer(&self) -> Result<(SharedScreen, OwnedFd), Failure> {
        let remote = &self.portal.remote;
        let mut asked = pin!(remote.start(&self.session, None, Default::default()));
        let mut withdrawn = pin!(async {
            while !self.withdrawn.load(Ordering::SeqCst) {
                Timer::after(LOOK_FOR_WITHDRAWAL).await;
            }
        });
        // The desktop need not answer a question whose session was closed,
        // so the wait ends on the withdrawal itself.
        let answer = block_on(poll_fn(|cx| match asked.as_mut().poll(cx) {
            Poll::Ready(answer) => Poll::Ready(Some(answer)),
            Poll::Pending => withdrawn.as_mut().poll(cx).map(|()| None),
        }));
        let Some(answer) = answer else {
            return Err("the question was withdrawn".into());
        };
        let answer = answer
            .and_then(|request| request.response())
            .map_err(|e| failed("the screen was not shared", e))?;
        let screens: Vec<_> =
            answer.streams().iter().map(|s| (s.pipe_wire_node_id(), s.size())).collect();
        let pointer_allowed = answer.devices().contains(DeviceType::POINTER);
        let screen = usable_answer(pointer_allowed, &screens).map_err(|why| why.to_string())?;
        let frames =
            block_on(self.portal.cast.open_pipe_wire_remote(&self.session, Default::default()))
                .map_err(|e| failed("getting the screen's frames", e))?;
        Ok((screen, frames))
    }
}

/// An open session: the screen is shared and the pointer can be moved.
/// Closed when dropped, if it was not closed before.
pub struct Sharing {
    portal: Arc<Portal>,
    session: Arc<Session<RemoteDesktop>>,
    screen: SharedScreen,
    frames: Option<OwnedFd>,
    open: bool,
}

impl Sharing {
    pub fn screen(&self) -> SharedScreen {
        self.screen
    }

    /// The handle through which the frames come. There is one; it can be
    /// taken once.
    pub fn take_frames_handle(&mut self) -> Option<OwnedFd> {
        self.frames.take()
    }

    /// Moves the pointer to a place on the shared screen, counted in that
    /// screen's own points from its top left corner. The desktop accepts
    /// only places inside the screen.
    pub fn move_to(&self, x: f64, y: f64) -> Result<(), Failure> {
        let remote = &self.portal.remote;
        let stream = self.screen.stream;
        block_on(remote.notify_pointer_motion_absolute(
            &self.session,
            stream,
            x,
            y,
            Default::default(),
        ))
        .map_err(|e| failed("moving the pointer", e))
    }

    /// Presses or lets go of the left button where the pointer is.
    pub fn left_button(&self, down: bool) -> Result<(), Failure> {
        let state = if down { KeyState::Pressed } else { KeyState::Released };
        let remote = &self.portal.remote;
        block_on(remote.notify_pointer_button(
            &self.session,
            LEFT_BUTTON,
            state,
            Default::default(),
        ))
        .map_err(|e| failed("using the left button", e))
    }

    /// Ends the session: the desktop stops the frames and takes no more
    /// input.
    pub fn close(mut self) -> Result<(), Failure> {
        self.open = false;
        block_on(self.session.close()).map_err(|e| failed("closing the session", e))
    }
}

impl Drop for Sharing {
    fn drop(&mut self) {
        if self.open {
            let _ = block_on(self.session.close());
        }
    }
}
