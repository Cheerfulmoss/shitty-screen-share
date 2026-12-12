//! What may be sent to the phone over the channel.

use crate::frame::Jpeg;
use crate::record::Ending;

/// Bytes the desk has approved for the phone. Only the desk can make one,
/// and it makes a picture only for a live session (law L2, row F3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outgoing {
    bytes: Vec<u8>,
}

/// The first byte of every message to the phone.
pub const KIND_PICTURE: u8 = 1;
pub const KIND_STATUS: u8 = 2;

/// Status codes, mirrored in `page.js`.
pub const STATUS_ASKED: u8 = 1;
pub const STATUS_APPROVED: u8 = 2;
pub const STATUS_LIVE: u8 = 3;
pub const STATUS_BUSY: u8 = 15;

/// The status code that tells the phone how its session ended. Pure.
pub fn status_of(ending: Ending) -> u8 {
    match ending {
        Ending::Denied => 10,
        Ending::NoAnswer => 11,
        Ending::StoppedOnComputer => 12,
        Ending::DesktopDeclined => 13,
        Ending::DesktopEnded | Ending::PhoneLeft => 14,
        Ending::BadMessage => 16,
        Ending::Quit => 17,
    }
}

impl Outgoing {
    pub(crate) fn status(code: u8) -> Outgoing {
        Outgoing {
            bytes: vec![KIND_STATUS, code],
        }
    }

    pub(crate) fn picture(jpeg: &Jpeg) -> Outgoing {
        let mut bytes = Vec::with_capacity(jpeg.bytes().len() + 1);
        bytes.push(KIND_PICTURE);
        bytes.extend_from_slice(jpeg.bytes());
        Outgoing { bytes }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn is_picture(&self) -> bool {
        self.bytes.first() == Some(&KIND_PICTURE)
    }
}
