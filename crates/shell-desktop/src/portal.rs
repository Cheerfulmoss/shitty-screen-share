//! The conversation with the desktop's portal (design 02, rows K1, K2).

use std::os::fd::OwnedFd;
use std::sync::Arc;

use ashpd::desktop::remote_desktop::{DeviceType, KeyState, RemoteDesktop, SelectDevicesOptions};
use ashpd::desktop::screencast::{CursorMode, Screencast, SelectSourcesOptions, SourceType};
use ashpd::desktop::{PersistMode, Session};
use async_io::block_on;

/// The left mouse button, as Linux numbers it (BTN_LEFT).
const LEFT_BUTTON: i32 = 0x110;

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

/// The screen the person chose to share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedScreen {
    /// Which stream of frames it is.
    pub stream: u32,
    pub width: u32,
    pub height: u32,
}

impl Portal {
    pub fn reach() -> Result<Arc<Portal>, Failure> {
        let remote =
            block_on(RemoteDesktop::new()).map_err(|e| failed("reaching the portal", e))?;
        let cast = block_on(Screencast::new()).map_err(|e| failed("reaching the portal", e))?;
        Ok(Arc::new(Portal { remote, cast }))
    }

    /// The versions of remote control and of screen sharing it speaks.
    pub fn versions(&self) -> (u32, u32) {
        (self.remote.version(), self.cast.version())
    }

    /// Prepares the question: one screen with the pointer drawn in, and
    /// the pointer only (row K1); nothing remembered (row K2). The person
    /// is not asked until `wait_for_answer`.
    pub fn prepare(self: &Arc<Portal>) -> Result<Question, Failure> {
        let session = block_on(self.remote.create_session(Default::default()))
            .map_err(|e| failed("opening a session", e))?;
        let devices = SelectDevicesOptions::default()
            .set_devices(DeviceType::POINTER)
            .set_persist_mode(PersistMode::DoNot);
        block_on(self.remote.select_devices(&session, devices))
            .and_then(|request| request.response())
            .map_err(|e| failed("asking for the pointer", e))?;
        let sources = SelectSourcesOptions::default()
            .set_cursor_mode(CursorMode::EMBEDDED)
            .set_sources(SourceType::MONITOR)
            .set_multiple(false)
            .set_persist_mode(PersistMode::DoNot);
        block_on(self.cast.select_sources(&session, sources))
            .and_then(|request| request.response())
            .map_err(|e| failed("asking for a screen", e))?;
        Ok(Question { portal: self.clone(), session: Arc::new(session) })
    }
}

/// A question ready to be put to the person at the computer.
pub struct Question {
    portal: Arc<Portal>,
    session: Arc<Session<RemoteDesktop>>,
}

/// Takes a question back, from another thread, while it waits for its
/// answer (row K7).
pub struct Withdrawer(Arc<Session<RemoteDesktop>>);

impl Withdrawer {
    /// Closes the session. The desktop takes its dialog away, and the
    /// waiting `wait_for_answer` returns a failure.
    pub fn withdraw(&self) -> Result<(), Failure> {
        block_on(self.0.close()).map_err(|e| failed("withdrawing the question", e))
    }
}

impl Question {
    pub fn withdrawer(&self) -> Withdrawer {
        Withdrawer(self.session.clone())
    }

    /// Shows the desktop's own dialog and waits for the person's answer.
    pub fn wait_for_answer(self) -> Result<Sharing, Failure> {
        let remote = &self.portal.remote;
        let answer = block_on(remote.start(&self.session, None, Default::default()))
            .and_then(|request| request.response())
            .map_err(|e| failed("the screen was not shared", e))?;
        if !answer.devices().contains(DeviceType::POINTER) {
            return Err("the pointer was not allowed".into());
        }
        let [stream] = answer.streams() else {
            return Err(format!("{} screens were shared, not one", answer.streams().len()));
        };
        let size =
            stream.size().and_then(|(w, h)| Some((u32::try_from(w).ok()?, u32::try_from(h).ok()?)));
        let Some((width, height)) = size.filter(|&(w, h)| w > 0 && h > 0) else {
            return Err(format!("the shared screen has no usable size: {:?}", stream.size()));
        };
        let screen = SharedScreen { stream: stream.pipe_wire_node_id(), width, height };
        let frames =
            block_on(self.portal.cast.open_pipe_wire_remote(&self.session, Default::default()))
                .map_err(|e| failed("getting the screen's frames", e))?;
        Ok(Sharing { portal: self.portal, session: self.session, screen, frames: Some(frames) })
    }
}

/// An open session: the screen is shared and the pointer can be moved.
pub struct Sharing {
    portal: Arc<Portal>,
    session: Arc<Session<RemoteDesktop>>,
    screen: SharedScreen,
    frames: Option<OwnedFd>,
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
    /// screen's own points from its top left corner.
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
    pub fn close(self) -> Result<(), Failure> {
        block_on(self.session.close()).map_err(|e| failed("closing the session", e))
    }
}
