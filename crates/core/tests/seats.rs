//! Design 01, "Numbers": places at the door.

use std::net::Ipv4Addr;

use sss_core::peer::{LanPeer, Net, TurnedAway};
use sss_core::seats::Seats;
use sss_core::tuning::{CONNECTIONS_MAX, CONNECTIONS_PER_ADDRESS};

fn peer(last: u8) -> LanPeer {
    let nets = [Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()];
    LanPeer::admit(Ipv4Addr::new(192, 168, 20, last).into(), &nets).unwrap()
}

// One device may hold 3 places and no more; another device is not affected.
// BREAK: places are not counted per address.
#[test]
fn one_address_cannot_take_more_than_its_share() {
    assert_eq!(CONNECTIONS_PER_ADDRESS, 3);
    let mut seats = Seats::new();
    for _ in 0..3 {
        assert_eq!(seats.take(peer(66)), Ok(()));
    }
    assert_eq!(seats.take(peer(66)), Err(TurnedAway::TooManyFromThisAddress));
    assert_eq!(seats.take(peer(198)), Ok(()));
}

// 8 places in all: three devices with 3, 3 and 2; the next is turned away
// even though its own address holds none.
// BREAK: the limit on all connections together is not enforced.
#[test]
fn all_addresses_together_cannot_take_more_than_there_are() {
    assert_eq!(CONNECTIONS_MAX, 8);
    let mut seats = Seats::new();
    for last in [1, 1, 1, 2, 2, 2, 3, 3] {
        assert_eq!(seats.take(peer(last)), Ok(()));
    }
    assert_eq!(seats.take(peer(4)), Err(TurnedAway::TooManyConnections));
}

// BREAK: a place given back is not free again, or frees another address's.
#[test]
fn a_place_given_back_is_free_again_for_that_address() {
    let mut seats = Seats::new();
    for _ in 0..3 {
        seats.take(peer(66)).unwrap();
    }
    seats.give_back(peer(198));
    assert_eq!(seats.take(peer(66)), Err(TurnedAway::TooManyFromThisAddress));
    seats.give_back(peer(66));
    assert_eq!(seats.take(peer(66)), Ok(()));
    assert_eq!(seats.take(peer(66)), Err(TurnedAway::TooManyFromThisAddress));
}
