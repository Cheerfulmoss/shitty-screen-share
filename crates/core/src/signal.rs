//! What the desk is told and what it answers: the words that pass between
//! the core and the shells.

use std::net::IpAddr;
use std::time::Duration;

use crate::console::Word;
use crate::desk::{PassedInput, SessionNo};
use crate::frame::Jpeg;
use crate::outgoing::Outgoing;
use crate::peer::{LanPeer, TurnedAway};
use crate::record::{Ending, Line};
use crate::request::Bad;

/// Which connection. Given out by the network shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConnId(pub u64);

/// Time since the program started. The desk has no clock: it is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment(pub Duration);

/// Something that happened.
#[derive(Debug)]
pub enum Event {
    TurnedAway { addr: IpAddr, why: TurnedAway },
    BadRequest { peer: LanPeer, why: Bad },
    PageServed { peer: LanPeer },
    Ask { conn: ConnId, peer: LanPeer },
    FromPhone { conn: ConnId, bytes: Vec<u8> },
    ChannelBroken { conn: ConnId },
    PhoneGone { conn: ConnId },
    Typed(Word),
    DesktopOpened { session: SessionNo },
    DesktopDeclined { session: SessionNo },
    DesktopEnded { session: SessionNo },
    Picture { session: SessionNo, jpeg: Jpeg },
    Tick,
}

/// Something to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Record(Line),
    Show(Shown),
    Tell { conn: ConnId, message: Outgoing },
    OpenDesktop { session: SessionNo },
    CloseDesktop { session: SessionNo },
    Apply(PassedInput),
    HangUp { conn: ConnId },
    Quit,
}

/// Something for the console to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    Question(LanPeer),
    Stage {
        peer: LanPeer,
        stage: Stage,
    },
    NothingAsking,
    /// `allow` came without the figures of the phone that is asking.
    WrongFigures,
    NothingToStop,
    /// Open mode: stopped, and no phone is let in until `open` is typed.
    Shut,
    Reopened,
    Words,
    /// The words there are in open mode, where nothing is allowed or denied.
    OpenWords,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Approved,
    /// Open mode: let in by its passphrase, with nothing left to answer.
    LetIn,
    Live,
    Ended(Ending),
}
