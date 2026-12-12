//! What is waiting to go to one phone.

use sss_core::newest::Newest;
use sss_core::outgoing::Outgoing;

/// Every status waits its turn. Of pictures, only the newest waits: a slow
/// phone gets the latest screen, not a backlog (rows F1, F2).
pub struct Mailbox {
    statuses: Vec<Outgoing>,
    picture: Newest<Outgoing>,
}

impl Default for Mailbox {
    fn default() -> Mailbox {
        Mailbox {
            statuses: Vec::new(),
            picture: Newest::empty(),
        }
    }
}

impl Mailbox {
    /// Mutates: adds a status, or replaces the waiting picture.
    pub fn put(&mut self, message: Outgoing) {
        if message.is_picture() {
            self.picture.put(message);
        } else {
            self.statuses.push(message);
        }
    }

    /// Mutates: takes everything waiting, statuses first, in order.
    pub fn take_all(&mut self) -> Vec<Outgoing> {
        let mut all = std::mem::take(&mut self.statuses);
        all.extend(self.picture.take());
        all
    }
}
