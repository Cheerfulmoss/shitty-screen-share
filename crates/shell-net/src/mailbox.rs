//! What is waiting to go to one phone.

use sss_core::newest::Newest;
use sss_core::outgoing::Outgoing;

/// Every status waits its turn. Of pictures, only the newest waits: a slow
/// phone gets the latest screen, not a backlog (rows F1, F2). A status
/// throws away the picture waiting before it: once the phone is told the
/// session's state has changed, an older picture must not follow (row C4).
pub struct Mailbox {
    statuses: Vec<Outgoing>,
    picture: Newest<Outgoing>,
}

impl Default for Mailbox {
    fn default() -> Mailbox {
        Mailbox { statuses: Vec::new(), picture: Newest::empty() }
    }
}

impl Mailbox {
    /// Mutates: replaces the waiting picture, or adds a status and drops
    /// the waiting picture.
    pub fn put(&mut self, message: Outgoing) {
        if message.is_picture() {
            self.picture.put(message);
        } else {
            self.picture.take();
            self.statuses.push(message);
        }
    }

    /// Mutates: takes what is waiting, statuses first, in order. The
    /// picture is taken only `with_picture`; otherwise it goes on waiting,
    /// to be replaced by any newer one.
    pub fn take(&mut self, with_picture: bool) -> Vec<Outgoing> {
        let mut all = std::mem::take(&mut self.statuses);
        if with_picture {
            all.extend(self.picture.take());
        }
        all
    }
}
