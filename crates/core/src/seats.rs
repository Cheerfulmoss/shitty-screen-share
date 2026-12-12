//! Places at the door ("Numbers": connections served at once).

use std::collections::HashMap;
use std::net::Ipv4Addr;

use crate::peer::{LanPeer, TurnedAway};
use crate::tuning::{CONNECTIONS_MAX, CONNECTIONS_PER_ADDRESS};

/// Counts the connections being served, in all and from each address, so
/// that one device cannot take every place.
#[derive(Debug, Default)]
pub struct Seats {
    taken: HashMap<Ipv4Addr, usize>,
}

impl Seats {
    pub fn new() -> Seats {
        Seats::default()
    }

    /// Mutates: takes a place for `peer`, or says why there is none.
    pub fn take(&mut self, peer: LanPeer) -> Result<(), TurnedAway> {
        if self.taken.values().sum::<usize>() >= CONNECTIONS_MAX {
            return Err(TurnedAway::TooManyConnections);
        }
        let from_here = self.taken.entry(peer.addr()).or_insert(0);
        if *from_here >= CONNECTIONS_PER_ADDRESS {
            return Err(TurnedAway::TooManyFromThisAddress);
        }
        *from_here += 1;
        Ok(())
    }

    /// Mutates: gives back a place taken for `peer`.
    pub fn give_back(&mut self, peer: LanPeer) {
        if let Some(from_here) = self.taken.get_mut(&peer.addr()) {
            *from_here -= 1;
            if *from_here == 0 {
                self.taken.remove(&peer.addr());
            }
        }
    }
}
