//! Rows F1 and F2 at the door: what waits for a slow phone.

use std::net::Ipv4Addr;
use std::time::Duration;

use sss_core::console::Word;
use sss_core::desk::Desk;
use sss_core::frame::Jpeg;
use sss_core::outgoing::Outgoing;
use sss_core::peer::{LanPeer, Net};
use sss_core::signal::{Action, ConnId, Event, Moment};
use sss_shell_net::mailbox::Mailbox;

/// A real session's messages, in order: asked, approved, live, then three
/// pictures. Only a desk can make them.
fn messages() -> Vec<Outgoing> {
    let nets = [Net::new(Ipv4Addr::new(192, 168, 1, 1), 24).unwrap()];
    let peer = LanPeer::admit("192.168.1.2".parse().unwrap(), &nets).unwrap();
    let mut desk = Desk::new(0);
    let now = Moment(Duration::ZERO);
    let mut actions = desk.handle(Event::Ask { conn: ConnId(1), peer }, now);
    actions.extend(desk.handle(Event::Typed(Word::Allow(desk.asking_code())), now));
    let open = |a: &Action| match a {
        Action::OpenDesktop { session } => Some(*session),
        _ => None,
    };
    let session = actions.iter().find_map(open).unwrap();
    actions.extend(desk.handle(Event::DesktopOpened { session }, now));
    for n in 1..=3 {
        let jpeg = Jpeg::new(vec![0xFF, 0xD8, n]).unwrap();
        actions.extend(desk.handle(Event::Picture { session, jpeg }, now));
    }
    let told = |a: Action| match a {
        Action::Tell { message, .. } => Some(message),
        _ => None,
    };
    actions.into_iter().filter_map(told).collect()
}

// BREAK: pictures queue up, or a status is dropped along with old pictures.
#[test]
fn every_status_waits_but_only_the_newest_picture() {
    let mut mailbox = Mailbox::default();
    for message in messages() {
        mailbox.put(message);
    }
    let mut waiting: Vec<Vec<u8>> = mailbox.take(true).iter().map(|m| m.bytes().to_vec()).collect();
    // The asking carries its four figures, which are not this test's.
    waiting[0].truncate(2);
    assert_eq!(
        waiting,
        [
            vec![2, 1],
            vec![2, 2],
            vec![2, 3],
            vec![1, 0, 0, 0, 0, 0x27, 0x10, 0x27, 0x10, 0xFF, 0xD8, 3]
        ]
    );
    assert!(mailbox.take(true).is_empty());
}

// Row C4: once the phone is told the session has ended, a picture that was
// already waiting must not follow.
// BREAK: a waiting picture is still sent after a later status.
#[test]
fn a_status_throws_away_the_picture_waiting_before_it() {
    let all = messages();
    let (live, picture) = (all[2].clone(), all[3].clone());
    let mut mailbox = Mailbox::default();
    mailbox.put(picture.clone());
    mailbox.put(live);
    let waiting: Vec<Vec<u8>> = mailbox.take(true).iter().map(|m| m.bytes().to_vec()).collect();
    assert_eq!(waiting, [vec![2, 3]]);
    // A picture that comes after the status is kept as usual, and goes
    // on waiting while pictures are not being taken.
    mailbox.put(picture);
    assert!(mailbox.take(false).is_empty());
    assert_eq!(mailbox.take(true).len(), 1);
}
