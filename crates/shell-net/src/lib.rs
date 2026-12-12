//! The door: the listening socket, HTTPS, and one thread per connection.
//! It decides nothing. It asks the core who may come in and what each
//! request means, and reports what happened.

mod conn;
pub mod mailbox;
mod talk;
mod tls;

use std::collections::HashMap;
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rustls::ServerConfig;
use sss_core::channel::base64;
use sss_core::outgoing::Outgoing;
use sss_core::page;
use sss_core::peer::{LanPeer, Net, TurnedAway};
use sss_core::phrase::{PHRASE_WORDS, Phrase};
use sss_core::seats::Seats;
use sss_core::signal::{ConnId, Event};
use sss_core::tuning::{ACCEPT_PAUSE, LOOK_AGAIN};

use crate::mailbox::Mailbox;

/// What the door needs to open.
pub struct Opening {
    /// The network whose address is listened on.
    pub listen_on: Net,
    /// The networks a peer may come from; it must be inside one of them.
    pub nets: Vec<Net>,
    pub port: u16,
    pub certificate: Vec<u8>,
    pub key: Vec<u8>,
    /// In open mode, the passphrase every request must carry.
    pub phrase: Option<Phrase>,
}

/// One phone's open channel, as the rest of the door sees it.
struct Phone {
    mailbox: Mutex<Mailbox>,
    hang_up: AtomicBool,
}

struct Shared {
    tls: Arc<ServerConfig>,
    host: String,
    phrase: Option<Phrase>,
    nets: Vec<Net>,
    page: String,
    script_hash: String,
    report: Box<dyn Fn(Event) + Send + Sync>,
    phones: Mutex<HashMap<ConnId, Arc<Phone>>>,
    seats: Mutex<Seats>,
    shut: AtomicBool,
    next_conn: AtomicU64,
}

/// Numbers for a passphrase, from the system's own randomness (design 05,
/// row O2).
pub fn random_numbers() -> io::Result<[u16; PHRASE_WORDS]> {
    use aws_lc_rs::rand::{SecureRandom, SystemRandom};
    let mut bytes = [0u8; 2 * PHRASE_WORDS];
    let unusable = |_| io::Error::other("the system gave no randomness");
    SystemRandom::new().fill(&mut bytes).map_err(unusable)?;
    Ok(std::array::from_fn(|n| u16::from_be_bytes([bytes[2 * n], bytes[2 * n + 1]])))
}

/// The open door.
pub struct Door {
    shared: Arc<Shared>,
}

impl Door {
    /// Starts listening. `report` is told everything that happens.
    pub fn open(
        opening: Opening,
        report: impl Fn(Event) + Send + Sync + 'static,
    ) -> io::Result<Door> {
        let listener = TcpListener::bind((opening.listen_on.addr(), opening.port))?;
        let host = listener.local_addr()?.to_string();
        let script = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, page::SCRIPT.as_bytes());
        let shared = Arc::new(Shared {
            tls: tls::config(&opening.certificate, &opening.key)?,
            host,
            phrase: opening.phrase,
            nets: opening.nets,
            page: page::html(),
            script_hash: base64(script.as_ref()),
            report: Box::new(report),
            phones: Mutex::new(HashMap::new()),
            seats: Mutex::new(Seats::new()),
            shut: AtomicBool::new(false),
            next_conn: AtomicU64::new(1),
        });
        let for_thread = shared.clone();
        thread::Builder::new()
            .name("door".into())
            .spawn(move || accept_all(&listener, &for_thread))?;
        Ok(Door { shared })
    }

    /// This program's own address and port, as a browser must name it.
    pub fn host(&self) -> &str {
        &self.shared.host
    }

    /// Puts a message in a phone's mailbox. Takes only what the desk has
    /// approved. A picture replaces any picture still waiting.
    pub fn tell(&self, conn: ConnId, message: Outgoing) {
        if let Some(phone) = self.shared.phone(conn) {
            lock(&phone.mailbox).put(message);
        }
    }

    /// Closes a phone's channel once its waiting messages have gone.
    pub fn hang_up(&self, conn: ConnId) {
        if let Some(phone) = self.shared.phone(conn) {
            phone.hang_up.store(true, Ordering::SeqCst);
        }
    }

    /// Waits, for at most `wait`, until every channel has closed, so that
    /// the last messages have left; then shuts the door for good: no
    /// channel carries anything more and no new connection is taken. A
    /// request that was already being read may still get its answer.
    pub fn see_out_and_shut(&self, wait: Duration) {
        let give_up = Instant::now() + wait;
        while Instant::now() < give_up && !lock(&self.shared.phones).is_empty() {
            thread::sleep(LOOK_AGAIN);
        }
        self.shared.shut.store(true, Ordering::SeqCst);
    }
}

impl Shared {
    fn phone(&self, conn: ConnId) -> Option<Arc<Phone>> {
        lock(&self.phones).get(&conn).cloned()
    }
}

/// A lock that a panicked thread held is still good enough to use: the
/// things locked here are whole after every step.
fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn accept_all(listener: &TcpListener, shared: &Arc<Shared>) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            // The system would not hand over a connection. Wait a moment
            // rather than ask again at once, over and over.
            thread::sleep(ACCEPT_PAUSE);
            continue;
        };
        let Ok(addr) = stream.peer_addr() else {
            continue;
        };
        if shared.shut.load(Ordering::SeqCst) {
            return;
        }
        match admit(addr, shared) {
            Ok(peer) => start(stream, peer, shared),
            // Dropping the stream closes it. Not one byte of it was read.
            Err(why) => (shared.report)(Event::TurnedAway { addr: addr.ip(), why }),
        }
    }
}

fn admit(addr: SocketAddr, shared: &Shared) -> Result<LanPeer, TurnedAway> {
    let peer = LanPeer::admit(addr.ip(), &shared.nets)?;
    lock(&shared.seats).take(peer)?;
    Ok(peer)
}

/// A place at the door. Given back when dropped, however the connection
/// ends, so a failure in one connection cannot use a place up for good.
struct Seat {
    peer: LanPeer,
    shared: Arc<Shared>,
}

impl Drop for Seat {
    fn drop(&mut self) {
        lock(&self.shared.seats).give_back(self.peer);
    }
}

fn start(stream: TcpStream, peer: LanPeer, shared: &Arc<Shared>) {
    let seat = Seat { peer, shared: shared.clone() };
    // If the thread cannot start, the closure is dropped and the place
    // with it.
    let _ = thread::Builder::new().name("connection".into()).spawn(move || {
        // The whole place moves into the thread and is given back
        // when the thread ends.
        let seat = seat;
        conn::serve(stream, seat.peer, &seat.shared);
    });
}
