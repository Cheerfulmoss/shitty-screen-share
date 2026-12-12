//! The desktop as the core sees it: something that can be asked to open,
//! then gives frames and takes input. The KDE shell implements this for
//! real; the practice desktop implements it for trying things out.

use crate::desk::PassedInput;
use crate::frame::Frame;

/// The desktop said no, or could not be asked. The text is for the console.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declined(pub String);

/// An open desktop session: its screen and its hands.
pub struct Opened {
    pub screen: Box<dyn Screen>,
    pub hands: Box<dyn Hands>,
}

pub trait Desktop: Send {
    /// Asks the desktop to share its screen and take input. Blocks until
    /// the person at the computer has answered. Mutates the desktop.
    fn open(&mut self) -> Result<Opened, Declined>;
}

pub trait Screen: Send {
    /// The next picture of the screen. Blocks until there is one. `None`
    /// means the session is over and there will be no more.
    fn next_frame(&mut self) -> Option<Frame>;
}

pub trait Hands: Send {
    /// Does one input. Takes only an input the desk has passed, so nothing
    /// can reach the pointer outside a live session (law L2). Mutates.
    fn apply(&mut self, input: PassedInput);

    /// Ends the session. After this the screen gives no more frames and the
    /// desktop takes no more input.
    fn close(self: Box<Self>);
}
