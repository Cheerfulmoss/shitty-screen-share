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
use sss_core::desktop::{SharedScreen, Withdrawal, usable_answer};
use sss_core::tuning::{
    DESKTOP_ANSWER_WAIT, DESKTOP_CLOSE_WAIT, DESKTOP_INPUT_WAIT, KDE_TURNS_VERTICAL_SCROLL,
};

/// The left mouse button, as Linux numbers it (BTN_LEFT).
const LEFT_BUTTON: i32 = 0x110;
/// How often a waiting question looks whether it has been withdrawn.
const LOOK_FOR_WITHDRAWAL: Duration = Duration::from_millis(100);

/// A failure, in words for the person at the computer.
pub type Failure = String;

fn failed(doing: &str, why: impl std::fmt::Display) -> Failure {
    format!("{doing}: {why}")
}

/// Waits for the desktop's answer, but only so long. The library sets no
/// limit of its own, and a desktop that stalls must not stall whoever
/// asks: that may be the thread the console's words are carried out on.
fn within<T>(
    doing: &str,
    wait: Duration,
    asked: impl Future<Output = ashpd::Result<T>>,
) -> Result<T, Failure> {
    let mut asked = pin!(asked);
    let mut too_long = pin!(Timer::after(wait));
    let answer = block_on(poll_fn(|cx| match asked.as_mut().poll(cx) {
        Poll::Ready(answer) => Poll::Ready(Some(answer)),
        Poll::Pending => too_long.as_mut().poll(cx).map(|_| None),
    }));
    match answer {
        Some(answer) => answer.map_err(|e| failed(doing, e)),
        None => Err(format!("{doing}: the desktop did not answer within {wait:?}")),
    }
}

/// Like `within`, for the questions that need no person.
fn soon<T>(doing: &str, asked: impl Future<Output = ashpd::Result<T>>) -> Result<T, Failure> {
    within(doing, DESKTOP_ANSWER_WAIT, asked)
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
        let remote = soon("reaching the portal", RemoteDesktop::new())?;
        let cast = soon("reaching the portal", Screencast::new())?;
        Ok(Arc::new(Portal { remote, cast }))
    }

    /// Asks the portal what it offers. A real question with a real answer:
    /// it fails when there is no portal, where the versions alone do not.
    pub fn offered(&self) -> Result<Offered, Failure> {
        let asking = "asking the portal what it offers";
        let devices = soon(asking, self.remote.available_device_types())?;
        let cursors = soon(asking, self.cast.available_cursor_modes())?;
        let sources = soon(asking, self.cast.available_source_types())?;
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
        let session = soon("opening a session", self.remote.create_session(Default::default()))?;
        let question = Question { portal: self.clone(), session };
        // From here on a failure closes the session it leaves behind.
        match question.choose() {
            Ok(()) => Ok(question),
            Err(why) => {
                let _ = close_within(&question.session, DESKTOP_CLOSE_WAIT);
                Err(why)
            }
        }
    }
}

/// A question ready to be put to the person at the computer.
pub struct Question {
    portal: Arc<Portal>,
    session: Session<RemoteDesktop>,
}

impl Question {
    fn choose(&self) -> Result<(), Failure> {
        let devices = SelectDevicesOptions::default()
            .set_devices(DeviceType::POINTER)
            .set_persist_mode(PersistMode::DoNot);
        let doing = "asking for the pointer";
        soon(doing, self.portal.remote.select_devices(&self.session, devices))?
            .response()
            .map_err(|e| failed(doing, e))?;
        let sources = SelectSourcesOptions::default()
            .set_cursor_mode(CursorMode::EMBEDDED)
            .set_sources(SourceType::MONITOR)
            .set_multiple(false)
            .set_persist_mode(PersistMode::DoNot);
        let doing = "asking for a screen";
        soon(doing, self.portal.cast.select_sources(&self.session, sources))?
            .response()
            .map_err(|e| failed(doing, e))
    }

    /// Shows the desktop's own dialog and waits for the person's answer,
    /// or for the question to be withdrawn (row K7), which closes the
    /// session and so takes the dialog away. Whatever goes wrong after the
    /// person has said yes, the session is closed again before this
    /// returns: nothing stays shared behind a failure.
    pub fn wait_for_answer(self, withdrawal: &Withdrawal) -> Result<Sharing, Failure> {
        let (screen, frames) = match self.answer(withdrawal) {
            Ok(usable) => usable,
            Err(why) => {
                let _ = close_within(&self.session, DESKTOP_CLOSE_WAIT);
                return Err(why);
            }
        };
        Ok(Sharing {
            portal: self.portal,
            session: self.session,
            screen,
            frames: Some(frames),
            open: AtomicBool::new(true),
        })
    }

    fn answer(&self, withdrawal: &Withdrawal) -> Result<(SharedScreen, OwnedFd), Failure> {
        let remote = &self.portal.remote;
        let mut asked = pin!(remote.start(&self.session, None, Default::default()));
        let mut withdrawn = pin!(async {
            while !withdrawal.is_withdrawn() {
                Timer::after(LOOK_FOR_WITHDRAWAL).await;
            }
        });
        // The desktop need not answer a question whose session was closed,
        // so the wait ends on the withdrawal itself. The withdrawal is
        // looked at first: a question already taken back is never put.
        let answer = block_on(poll_fn(|cx| match withdrawn.as_mut().poll(cx) {
            Poll::Ready(()) => Poll::Ready(None),
            Poll::Pending => asked.as_mut().poll(cx).map(Some),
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
        let handing = self.portal.cast.open_pipe_wire_remote(&self.session, Default::default());
        let frames = soon("getting the screen's frames", handing)?;
        Ok((screen, frames))
    }
}

/// An open session: the screen is shared and the pointer can be moved.
/// Closed when dropped, if it was not closed before.
pub struct Sharing {
    portal: Arc<Portal>,
    session: Session<RemoteDesktop>,
    screen: SharedScreen,
    frames: Option<OwnedFd>,
    /// Whether the session is still to be closed.
    open: AtomicBool,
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

    /// Another handle to the same frames, for a share that is kept from
    /// one phone's session to the next (design 05, row O7).
    pub fn frames_again(&self) -> Result<OwnedFd, Failure> {
        let handing = self.portal.cast.open_pipe_wire_remote(&self.session, Default::default());
        soon("getting the screen's frames again", handing)
    }

    /// Ends the session as `close` does, for a share that is held in more
    /// than one place and so cannot be given up whole. Closes once: a
    /// second asking, or the share being dropped later, does nothing.
    pub fn close_shared(&self) -> Result<(), Failure> {
        if !self.open.swap(false, Ordering::SeqCst) {
            return Ok(());
        }
        close_within(&self.session, DESKTOP_CLOSE_WAIT)
    }

    /// Moves the pointer to a place on the shared screen, counted in that
    /// screen's own points from its top left corner. The desktop accepts
    /// only places inside the screen.
    pub fn move_to(&self, x: f64, y: f64) -> Result<(), Failure> {
        let (remote, stream) = (&self.portal.remote, self.screen.stream);
        let moving =
            remote.notify_pointer_motion_absolute(&self.session, stream, x, y, Default::default());
        within("moving the pointer", DESKTOP_INPUT_WAIT, moving)
    }

    /// Presses or lets go of the left button where the pointer is.
    pub fn left_button(&self, down: bool) -> Result<(), Failure> {
        let state = if down { KeyState::Pressed } else { KeyState::Released };
        let using = self.portal.remote.notify_pointer_button(
            &self.session,
            LEFT_BUTTON,
            state,
            Default::default(),
        );
        within("using the left button", DESKTOP_INPUT_WAIT, using)
    }

    /// Scrolls whatever is under the pointer, across and down, in the
    /// screen's own points. The desktop's portal has no use for being told
    /// that a scroll has ended, so it is not told.
    pub fn scroll(&self, across: f64, down: f64) -> Result<(), Failure> {
        let down = if KDE_TURNS_VERTICAL_SCROLL { -down } else { down };
        let scrolling =
            self.portal.remote.notify_pointer_axis(&self.session, across, down, Default::default());
        within("scrolling", DESKTOP_INPUT_WAIT, scrolling)
    }

    /// Ends the session: the desktop stops the frames and takes no more
    /// input. Waits only so long for the desktop to confirm (row K6).
    pub fn close(self) -> Result<(), Failure> {
        self.close_shared()
    }
}

impl Drop for Sharing {
    fn drop(&mut self) {
        let _ = self.close_shared();
    }
}

/// Asks the desktop to close a session and waits at most `wait` for it to
/// say it has. A session the desktop has ended itself (from its tray
/// icon, say) is no longer there to close, and that counts as closed.
fn close_within(session: &Session<RemoteDesktop>, wait: Duration) -> Result<(), Failure> {
    within("closing the session", wait, async {
        match session.close().await {
            Err(why) if already_gone(&why) => Ok(()),
            closed => closed,
        }
    })
}

/// Whether the desktop's answer says that what was asked is not there:
/// the message bus's own errors for an object, method or interface it
/// does not know. Anything else is reported as not confirmed closed,
/// which errs on the loud side.
fn already_gone(why: &ashpd::Error) -> bool {
    use ashpd::zbus::Error as Bus;
    use ashpd::{Error, PortalError};
    let (Error::Portal(PortalError::ZBus(bus)) | Error::Zbus(bus)) = why else { return false };
    let Bus::MethodError(name, ..) = bus else { return false };
    ["UnknownObject", "UnknownMethod", "UnknownInterface"]
        .iter()
        .any(|kind| name.as_str() == format!("org.freedesktop.DBus.Error.{kind}"))
}
