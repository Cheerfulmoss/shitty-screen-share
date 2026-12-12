//! The record: one line for everything that is asked, refused, approved,
//! started and ended (row G3). No line can hold a frame or a position:
//! there is no variant to put one in. Everything here is pure.

use std::fmt;
use std::net::IpAddr;

use crate::peer::{LanPeer, TurnedAway};
use crate::request::Bad;

/// How a session ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Denied,
    NoAnswer,
    StoppedOnComputer,
    DesktopDeclined,
    DesktopEnded,
    PhoneLeft,
    BadMessage,
    Quit,
}

/// One line of the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Listening {
        host: String,
        open: bool,
    },
    TurnedAway {
        addr: IpAddr,
        why: TurnedAway,
    },
    BadRequest {
        peer: LanPeer,
        why: Bad,
    },
    PageServed {
        peer: LanPeer,
    },
    Asked {
        peer: LanPeer,
    },
    Busy {
        peer: LanPeer,
    },
    /// Open mode: `stop` shut the door to every phone; `open` opened it.
    DoorShut,
    DoorOpened,
    /// Turned away: too many askings in a minute.
    TooMany {
        peer: LanPeer,
    },
    /// Open mode after `stop`: turned away until `open` is typed.
    Shut {
        peer: LanPeer,
    },
    Allowed {
        peer: LanPeer,
        /// In open mode: by its passphrase, not by a person here.
        by_phrase: bool,
    },
    Live {
        peer: LanPeer,
    },
    Ended {
        peer: LanPeer,
        why: Ending,
        early_inputs: u32,
        dropped_inputs: u32,
    },
    /// Lines left out of the last minute, to keep the record small.
    HeldBack {
        count: u32,
    },
    Stopping,
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Line::Listening { host, open: false } => write!(f, "LISTENING on https://{host}"),
            Line::Listening { host, open: true } => {
                write!(f, "LISTENING on https://{host} in OPEN MODE: a passphrase lets a phone in")
            }
            Line::TurnedAway { addr, why } => write!(f, "TURNED-AWAY {addr} ({why:?})"),
            Line::BadRequest { peer, why } => write!(f, "BAD-REQUEST {} ({why:?})", peer.addr()),
            Line::PageServed { peer } => write!(f, "PAGE {}", peer.addr()),
            Line::Asked { peer } => write!(f, "ASKED {}", peer.addr()),
            Line::Busy { peer } => write!(f, "BUSY {} (another session is open)", peer.addr()),
            Line::DoorShut => f.write_str("DOOR SHUT (no phone is let in until open is typed)"),
            Line::DoorOpened => f.write_str("DOOR OPENED (phones with the passphrase are let in)"),
            Line::TooMany { peer } => write!(f, "TOO MANY {} (askings this minute)", peer.addr()),
            Line::Shut { peer } => write!(f, "SHUT {} (stopped here until opened)", peer.addr()),
            Line::Allowed { peer, by_phrase: false } => write!(f, "ALLOWED {}", peer.addr()),
            Line::Allowed { peer, by_phrase: true } => {
                write!(f, "ALLOWED {} (open mode: by its passphrase)", peer.addr())
            }
            Line::Live { peer } => write!(f, "LIVE {}", peer.addr()),
            Line::Ended { peer, why, early_inputs, dropped_inputs } => write!(
                f,
                "ENDED {} ({why:?}; inputs before live: {early_inputs}; \
                 inputs over the limit: {dropped_inputs})",
                peer.addr()
            ),
            Line::HeldBack { count } => {
                write!(f, "HELD-BACK {count} lines left out of the last minute")
            }
            Line::Stopping => write!(f, "STOPPING"),
        }
    }
}

/// A time for the front of a record line, from seconds since 1970, in UTC.
pub fn stamp(unix_seconds: u64) -> String {
    let days = unix_seconds / 86_400;
    let in_day = unix_seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}Z",
        in_day / 3_600,
        in_day % 3_600 / 60,
        in_day % 60
    )
}

/// Days since 1970-01-01 to year, month, day (the well-known civil-from-days
/// sum, for dates on or after 1970).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}
