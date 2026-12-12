//! Who may connect (law L1, rows A1 to A4).

use std::net::{IpAddr, Ipv4Addr};

/// Whether this build also takes this computer itself for a phone, as the
/// tests need. Said out loud by the program when it starts.
pub const TEST_PEERS: bool = cfg!(feature = "test-peers");

/// One network this computer is on. Pure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Net {
    addr: Ipv4Addr,
    prefix: u8,
}

/// Why an address and prefix are not a home network.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotHome {
    NotPrivate,
    BadPrefix,
}

/// Why a connection is turned away.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnedAway {
    NotIpv4,
    NotPrivate,
    NotOnOurNetworks,
    TooManyConnections,
    TooManyFromThisAddress,
}

/// True for the address ranges a home network uses. Pure.
fn is_home(addr: Ipv4Addr) -> bool {
    addr.is_private() || (cfg!(feature = "test-peers") && addr.is_loopback())
}

impl Net {
    /// Pure. Refuses anything that is not a private network. The prefix
    /// must be 8 to 32: no home network is wider, and a wider one would
    /// reach across several private ranges at once.
    pub fn new(addr: Ipv4Addr, prefix: u8) -> Result<Net, NotHome> {
        if !(8..=32).contains(&prefix) {
            return Err(NotHome::BadPrefix);
        }
        if !is_home(addr) {
            return Err(NotHome::NotPrivate);
        }
        Ok(Net { addr, prefix })
    }

    /// This computer's own address on the network. Pure.
    pub fn addr(&self) -> Ipv4Addr {
        self.addr
    }

    /// Whether `other` is inside this network. Pure.
    pub fn holds(&self, other: Ipv4Addr) -> bool {
        let mask = u32::MAX << (32 - u32::from(self.prefix));
        u32::from(self.addr) & mask == u32::from(other) & mask
    }
}

/// An address that passed the home-network check. The only way to make one
/// is `admit`, so anything that takes a `LanPeer` cannot serve a stranger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LanPeer {
    addr: Ipv4Addr,
}

impl LanPeer {
    /// Pure. `peer` must be the address of the connection itself (row A4).
    pub fn admit(peer: IpAddr, nets: &[Net]) -> Result<LanPeer, TurnedAway> {
        let IpAddr::V4(addr) = peer else {
            return Err(TurnedAway::NotIpv4);
        };
        if !is_home(addr) {
            return Err(TurnedAway::NotPrivate);
        }
        if !nets.iter().any(|net| net.holds(addr)) {
            return Err(TurnedAway::NotOnOurNetworks);
        }
        Ok(LanPeer { addr })
    }

    /// Pure.
    pub fn addr(&self) -> Ipv4Addr {
        self.addr
    }
}

/// Reads the home networks out of the output of `ip -o -4 addr show`. Pure.
/// Addresses that are not private are left out on purpose: they are not home.
pub fn nets_from_ip_output(text: &str) -> Vec<Net> {
    text.lines().filter_map(net_from_line).collect()
}

/// Pure. One line looks like `2: eth0    inet 192.168.1.5/24 brd ...`.
fn net_from_line(line: &str) -> Option<Net> {
    let mut words = line.split_whitespace();
    words.find(|word| *word == "inet")?;
    let (addr, prefix) = words.next()?.split_once('/')?;
    Net::new(addr.parse().ok()?, prefix.parse().ok()?).ok()
}
