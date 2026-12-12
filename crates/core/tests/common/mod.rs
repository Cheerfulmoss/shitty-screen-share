//! Shared by the desk's tests: a phone, a clock, and desks at each stage.

#![allow(dead_code)]

use std::net::Ipv4Addr;
use std::time::Duration;

use sss_core::console::Word;
use sss_core::desk::{Desk, SessionNo};
use sss_core::frame::Jpeg;
use sss_core::peer::{LanPeer, Net};
use sss_core::record::{Ending, Line};
use sss_core::signal::{Action, ConnId, Event, Moment};

pub const PHONE: ConnId = ConnId(1);
pub const OTHER: ConnId = ConnId(2);
pub const MOVE: [u8; 5] = [1, 0x13, 0x88, 0x09, 0xC4];

pub fn peer(last: u8) -> LanPeer {
    let nets = [Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()];
    LanPeer::admit(Ipv4Addr::new(192, 168, 20, last).into(), &nets).unwrap()
}

pub fn at(seconds: u64) -> Moment {
    Moment(Duration::from_secs(seconds))
}

pub fn jpeg() -> Jpeg {
    Jpeg::new(vec![0xFF, 0xD8, 7, 7]).unwrap()
}

pub fn statuses(actions: &[Action]) -> Vec<(ConnId, Vec<u8>)> {
    let told = |a: &Action| match a {
        // The figures that come with an asking differ from desk to desk,
        // and are left out here; tests of them look at the message itself.
        Action::Tell { conn, message } => match message.bytes() {
            [2, 1, _, _] => Some((*conn, vec![2, 1])),
            bytes => Some((*conn, bytes.to_vec())),
        },
        _ => None,
    };
    actions.iter().filter_map(told).collect()
}

/// `allow` as it must be typed for the phone that is asking: with its
/// figures.
pub fn allow(desk: &Desk) -> Word {
    Word::Allow(desk.asking_code())
}

pub fn session_of(actions: &[Action]) -> SessionNo {
    let opened = |a: &Action| match a {
        Action::OpenDesktop { session } => Some(*session),
        _ => None,
    };
    actions.iter().find_map(opened).expect("the desktop was not asked to open")
}

pub fn asked() -> Desk {
    let mut desk = Desk::new(0);
    desk.handle(Event::Ask { conn: PHONE, peer: peer(198) }, at(0));
    desk
}

pub fn approved() -> (Desk, SessionNo) {
    let mut desk = asked();
    let session = session_of(&desk.handle(Event::Typed(allow(&desk)), at(0)));
    (desk, session)
}

pub fn live() -> (Desk, SessionNo) {
    let (mut desk, session) = approved();
    desk.handle(Event::DesktopOpened { session }, at(0));
    (desk, session)
}

pub fn ended(actions: &[Action]) -> Option<Ending> {
    let ending = |a: &Action| match a {
        Action::Record(Line::Ended { why, .. }) => Some(*why),
        _ => None,
    };
    actions.iter().find_map(ending)
}
