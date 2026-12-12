//! The desktop as the core sees it: something that can be asked to open,
//! then gives frames and takes input. The KDE shell implements this for
//! real; the practice desktop implements it for trying things out.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use crate::desk::PassedInput;
use crate::frame::{Frame, Part};

/// The desktop said no, or could not be asked. The text is for the console.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declined(pub String);

/// An open desktop session: its screen and its hands.
pub struct Opened {
    pub screen: Box<dyn Screen>,
    pub hands: Box<dyn Hands>,
}

/// A way to take back a question that is still waiting for the person at
/// the computer (design 02, row K7). The one who asked keeps a copy and
/// may withdraw at any time; the desktop looks at its copy while it waits.
#[derive(Debug, Clone, Default)]
pub struct Withdrawal(Arc<AtomicBool>);

impl Withdrawal {
    pub fn new() -> Withdrawal {
        Withdrawal::default()
    }

    /// Mutates: from now on the question counts as taken back.
    pub fn withdraw(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_withdrawn(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// Which part of the screen the phone has asked to be shown (design 04).
/// The hands, which are told, and the screen, which cuts the frames, each
/// hold a copy.
#[derive(Debug, Clone)]
pub struct Wanted(Arc<Mutex<Part>>);

impl Wanted {
    /// The whole screen, until told otherwise.
    pub fn new() -> Wanted {
        Wanted(Arc::new(Mutex::new(Part::WHOLE)))
    }

    /// Mutates: from now on this part is asked for.
    pub fn set(&self, part: Part) {
        *self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = part;
    }

    pub fn get(&self) -> Part {
        *self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl Default for Wanted {
    fn default() -> Wanted {
        Wanted::new()
    }
}

/// What a screen last gave: of which frame, counted as they came, and
/// which part of it. A picture is due when a frame has come that was not
/// given, or another part is wanted than was given, even of the same
/// frame: a screen that is not changing sends no new one (row V5).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Given(Option<(u64, Part)>);

impl Given {
    /// Whether `part` of the newest of `came` frames is still to give.
    /// Mutates: if so, it now counts as given.
    pub fn due(&mut self, came: u64, part: Part) -> bool {
        let due = came > 0 && self.0 != Some((came, part));
        if due {
            self.0 = Some((came, part));
        }
        due
    }
}

pub trait Desktop: Send {
    /// Asks the desktop to share its screen and take input. Blocks until
    /// the person at the computer has answered, or the question is
    /// withdrawn, which counts as a no. Mutates the desktop.
    fn open(&mut self, withdrawal: &Withdrawal) -> Result<Opened, Declined>;
}

/// The screen will give no more frames. It carries words, for the console,
/// when that is because something went wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScreenOver(pub Option<String>);

pub trait Screen: Send {
    /// The next picture of the screen. Blocks until there is one, or
    /// until the session is over and there will be no more.
    fn next_frame(&mut self) -> Result<Frame, ScreenOver>;
}

pub trait Hands: Send {
    /// Does one input. Takes only an input the desk has passed, so nothing
    /// can reach the pointer outside a live session (law L2). Mutates.
    /// A failure, in words for the console, means these hands can do no
    /// more: whoever holds them ends the session.
    fn apply(&mut self, input: PassedInput) -> Result<(), String>;

    /// Ends the session. After this the screen gives no more frames and the
    /// desktop takes no more input. A failure, in words for the console,
    /// means the desktop did not confirm that.
    fn close(self: Box<Self>) -> Result<(), String>;
}

/// The screen the desktop agreed to share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedScreen {
    /// Which stream of frames it is.
    pub stream: u32,
    /// Its size in the desktop's own points, which is what pointer
    /// positions are counted in. The frames may have more pixels than this.
    pub width: u32,
    pub height: u32,
}

/// Why a yes from the desktop cannot be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotUsable {
    PointerNotAllowed,
    NotOneScreen { shared: usize },
    NoUsableSize,
}

impl std::fmt::Display for NotUsable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotUsable::PointerNotAllowed => write!(f, "the pointer was not allowed"),
            NotUsable::NotOneScreen { shared } => {
                write!(f, "{shared} screens were shared, not one")
            }
            NotUsable::NoUsableSize => write!(f, "the shared screen has no usable size"),
        }
    }
}

/// Reads the desktop's yes: the pointer must be allowed, and exactly one
/// screen shared, with a size (design 02, row K1). Pure. `screens` holds,
/// for each shared screen, its stream and the size the desktop gave.
pub fn usable_answer(
    pointer_allowed: bool,
    screens: &[(u32, Option<(i32, i32)>)],
) -> Result<SharedScreen, NotUsable> {
    if !pointer_allowed {
        return Err(NotUsable::PointerNotAllowed);
    }
    let &[(stream, size)] = screens else {
        return Err(NotUsable::NotOneScreen { shared: screens.len() });
    };
    let size = size.and_then(|(w, h)| Some((u32::try_from(w).ok()?, u32::try_from(h).ok()?)));
    match size {
        Some((width, height)) if width > 0 && height > 0 => {
            Ok(SharedScreen { stream, width, height })
        }
        _ => Err(NotUsable::NoUsableSize),
    }
}
