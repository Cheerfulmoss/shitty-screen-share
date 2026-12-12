//! What may be sent to the phone over the channel.

use crate::code::Code;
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

/// What the phone is told about its session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Asked,
    Approved,
    Live,
    Busy,
    /// Too many askings in a minute: this one was not taken in.
    TooMany,
    Ended(Ending),
}

impl Status {
    /// The number sent to the phone, mirrored in `page.js`. Pure. Every
    /// code of 10 or more means the session is over.
    pub fn code(self) -> u8 {
        match self {
            Status::Asked => 1,
            Status::Approved => 2,
            Status::Live => 3,
            Status::Ended(Ending::Denied) => 10,
            Status::Ended(Ending::NoAnswer) => 11,
            Status::Ended(Ending::StoppedOnComputer) => 12,
            Status::Ended(Ending::DesktopDeclined) => 13,
            Status::Ended(Ending::DesktopEnded | Ending::PhoneLeft) => 14,
            Status::Busy => 15,
            Status::Ended(Ending::BadMessage) => 16,
            Status::Ended(Ending::Quit) => 17,
            Status::TooMany => 18,
        }
    }
}

impl Outgoing {
    pub(crate) fn status(status: Status) -> Outgoing {
        Outgoing { bytes: vec![KIND_STATUS, status.code()] }
    }

    /// That the phone's asking was heard, with the figures to type at the
    /// computer where there are any.
    pub(crate) fn asked(code: Option<Code>) -> Outgoing {
        let mut bytes = vec![KIND_STATUS, Status::Asked.code()];
        bytes.extend(code.iter().flat_map(|code| code.bytes()));
        Outgoing { bytes }
    }

    pub(crate) fn picture(jpeg: &Jpeg) -> Outgoing {
        // Row V3: the kind, the four edges of the part shown, the picture.
        let mut bytes = Vec::with_capacity(jpeg.bytes().len() + 9);
        bytes.push(KIND_PICTURE);
        for edge in jpeg.part().edges() {
            bytes.extend_from_slice(&edge.to_be_bytes());
        }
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
