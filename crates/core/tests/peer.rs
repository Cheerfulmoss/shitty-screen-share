//! Design 01, "Who may connect" (law L1).

use std::net::{IpAddr, Ipv4Addr};

use sss_core::peer::{LanPeer, Net, NotHome, TurnedAway, nets_from_ip_output};

fn home() -> Vec<Net> {
    vec![Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()]
}

fn v4(a: u8, b: u8, c: u8, d: u8) -> IpAddr {
    IpAddr::V4(Ipv4Addr::new(a, b, c, d))
}

// Row A1.
// BREAK: admit turns away an address that is on our own network.
#[test]
fn a_private_address_on_our_network_is_admitted() {
    let peer = LanPeer::admit(v4(192, 168, 20, 198), &home()).unwrap();
    assert_eq!(peer.addr(), Ipv4Addr::new(192, 168, 20, 198));
}

// Row A1.
// BREAK: admit stops checking that the address is inside one of our networks.
#[test]
fn a_private_address_on_another_network_is_turned_away() {
    assert_eq!(LanPeer::admit(v4(192, 168, 21, 5), &home()), Err(TurnedAway::NotOnOurNetworks));
    assert_eq!(LanPeer::admit(v4(10, 0, 0, 5), &home()), Err(TurnedAway::NotOnOurNetworks));
    assert_eq!(LanPeer::admit(v4(192, 168, 20, 198), &[]), Err(TurnedAway::NotOnOurNetworks));
}

// Row A1. Each network here, by its prefix of 8, also holds addresses that
// are not private: 172.16.0.1/8 holds 172.32.0.1, and 192.168.1.1/8 holds
// 192.0.2.2. The peer's own address must still be private.
// BREAK: admit stops checking that the address itself is private.
#[test]
fn an_address_that_is_not_private_is_turned_away_whatever_the_networks() {
    let wide = [
        Net::new(Ipv4Addr::new(172, 16, 0, 1), 8).unwrap(),
        Net::new(Ipv4Addr::new(192, 168, 1, 1), 8).unwrap(),
    ];
    assert!(wide[0].holds(Ipv4Addr::new(172, 32, 0, 1)));
    for peer in [v4(172, 32, 0, 1), v4(192, 0, 2, 2), v4(8, 8, 8, 8), v4(169, 254, 1, 1)] {
        assert_eq!(LanPeer::admit(peer, &wide), Err(TurnedAway::NotPrivate), "{peer}");
    }
}

// Row A1, with the test-peers feature off as it is in every shipped build.
// BREAK: the loopback address counts as home without the feature.
#[cfg(not(feature = "test-peers"))]
#[test]
fn this_computer_itself_is_turned_away() {
    let nets = [Net::new(Ipv4Addr::new(10, 0, 0, 1), 8).unwrap()];
    assert_eq!(LanPeer::admit(v4(127, 0, 0, 1), &nets), Err(TurnedAway::NotPrivate));
    assert_eq!(Net::new(Ipv4Addr::LOCALHOST, 8), Err(NotHome::NotPrivate));
}

// Row A3.
// BREAK: an IPv6 address that wraps a private IPv4 address is unwrapped and admitted.
#[test]
fn ipv6_is_turned_away_even_when_it_wraps_a_home_address() {
    let wrapped = IpAddr::V6(Ipv4Addr::new(192, 168, 20, 198).to_ipv6_mapped());
    assert_eq!(LanPeer::admit(wrapped, &home()), Err(TurnedAway::NotIpv4));
    assert_eq!(LanPeer::admit("fe80::1".parse().unwrap(), &home()), Err(TurnedAway::NotIpv4));
}

// Row A1: what counts as one of our networks. A prefix under 8 would
// reach across several private ranges, so it is refused: 10.0.0.1/0 would
// otherwise hold every address there is.
// BREAK: a public address, or a prefix under 8, is accepted as a home network.
#[test]
fn a_network_must_be_private_and_no_wider_than_a_private_range() {
    assert_eq!(Net::new(Ipv4Addr::new(8, 8, 8, 8), 24), Err(NotHome::NotPrivate));
    assert_eq!(Net::new(Ipv4Addr::new(192, 168, 1, 1), 33), Err(NotHome::BadPrefix));
    assert_eq!(Net::new(Ipv4Addr::new(10, 0, 0, 1), 7), Err(NotHome::BadPrefix));
    assert_eq!(Net::new(Ipv4Addr::new(10, 0, 0, 1), 0), Err(NotHome::BadPrefix));
    assert!(Net::new(Ipv4Addr::new(10, 0, 0, 1), 8).is_ok());
}

// Row A1: the network sum. 192.168.20.180/24 covers 192.168.20.0 to .255.
// A /16 from 172.16.5.9 covers 172.16.0.0 to 172.16.255.255. A /32 covers
// one address.
// BREAK: the mask is taken from the wrong end of the address.
#[test]
fn a_network_holds_exactly_its_own_addresses() {
    let net = Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap();
    assert!(net.holds(Ipv4Addr::new(192, 168, 20, 0)));
    assert!(net.holds(Ipv4Addr::new(192, 168, 20, 255)));
    assert!(!net.holds(Ipv4Addr::new(192, 168, 21, 180)));
    assert!(!net.holds(Ipv4Addr::new(193, 168, 20, 180)));
    let wide = Net::new(Ipv4Addr::new(172, 16, 5, 9), 16).unwrap();
    assert!(wide.holds(Ipv4Addr::new(172, 16, 255, 255)));
    assert!(!wide.holds(Ipv4Addr::new(172, 17, 5, 9)));
    let one = Net::new(Ipv4Addr::new(10, 1, 2, 3), 32).unwrap();
    assert!(one.holds(Ipv4Addr::new(10, 1, 2, 3)));
    assert!(!one.holds(Ipv4Addr::new(10, 1, 2, 2)));
}

// "Addresses": the computer's own networks are read from `ip`.
// BREAK: the prefix after the slash is ignored or read from the wrong word.
#[test]
fn home_networks_are_read_from_ip_output() {
    let text = "1: lo    inet 127.0.0.1/8 scope host lo\\       valid_lft forever\n\
                2: enp3s0    inet 192.168.20.180/24 brd 192.168.20.255 scope global enp3s0\n\
                3: wwan0    inet 203.0.113.9/30 scope global wwan0\n\
                4: docker0    inet 172.17.0.1/16 brd 172.17.255.255 scope global docker0\n\
                5: junk    inet not-an-address/24\n\
                6: none\n";
    let nets = nets_from_ip_output(text);
    let private: Vec<Net> = nets.into_iter().filter(|n| n.addr().is_private()).collect();
    assert_eq!(
        private,
        vec![
            Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap(),
            Net::new(Ipv4Addr::new(172, 17, 0, 1), 16).unwrap(),
        ]
    );
    assert!(private[0].holds(Ipv4Addr::new(192, 168, 20, 198)));
    assert!(!private[0].holds(Ipv4Addr::new(192, 168, 21, 198)));
}
