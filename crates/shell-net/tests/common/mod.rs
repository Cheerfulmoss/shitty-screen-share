//! A door on the loopback address for the tests to knock on. Needs the
//! core's `test-peers` feature, which this crate's tests turn on.

#![allow(dead_code)]

use std::net::{Ipv4Addr, TcpStream};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_core::signal::Event;
use sss_shell_net::{Door, Opening};
use sss_test_phone::Phone;

pub struct Fixture {
    pub door: Door,
    pub events: Receiver<Event>,
    pub certificate: Vec<u8>,
}

pub fn loopback() -> Net {
    Net::new(Ipv4Addr::LOCALHOST, 8).unwrap()
}

/// One certificate and key for the whole test run, made once.
fn certificate_and_key() -> &'static (Vec<u8>, Vec<u8>) {
    static MADE: OnceLock<(Vec<u8>, Vec<u8>)> = OnceLock::new();
    MADE.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("sss-net-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (certificate, key) = (dir.join("certificate.pem"), dir.join("key.pem"));
        let made = Command::new("openssl")
            .args(["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:prime256v1"])
            .args(["-nodes", "-days", "2", "-subj", "/CN=test"])
            .args(["-addext", "subjectAltName=IP:127.0.0.1", "-keyout"])
            .arg(&key)
            .arg("-out")
            .arg(&certificate)
            .output()
            .unwrap();
        assert!(made.status.success(), "openssl failed");
        let pair = (std::fs::read(certificate).unwrap(), std::fs::read(key).unwrap());
        std::fs::remove_dir_all(dir).unwrap();
        pair
    })
}

/// Opens a door on a free loopback port, admitting peers inside `nets`.
pub fn open(nets: Vec<Net>) -> Fixture {
    open_with(nets, None)
}

/// As `open`; with a passphrase, in open mode.
pub fn open_with(nets: Vec<Net>, phrase: Option<Phrase>) -> Fixture {
    let (certificate, key) = certificate_and_key().clone();
    let (listen_on, certificate_too) = (loopback(), certificate.clone());
    let opening = Opening { listen_on, nets, port: 0, certificate: certificate_too, key, phrase };
    let (send, events) = mpsc::channel();
    let door = Door::open(opening, move |event| drop(send.send(event))).unwrap();
    Fixture { door, events, certificate }
}

impl Fixture {
    pub fn next_event(&self) -> Event {
        self.events.recv_timeout(Duration::from_secs(8)).expect("no event came")
    }

    pub fn no_event_for(&self, wait: Duration) {
        if let Ok(event) = self.events.recv_timeout(wait) {
            panic!("an event came that should not have: {event:?}");
        }
    }

    pub fn tcp(&self) -> TcpStream {
        sss_test_phone::tcp(self.door.host())
    }

    pub fn phone(&self) -> Phone {
        sss_test_phone::phone(self.door.host(), &self.certificate)
    }

    pub fn ask(&self, head: &str) -> String {
        sss_test_phone::ask(self.door.host(), &self.certificate, head)
    }

    pub fn page_request(&self) -> String {
        sss_test_phone::page_request(self.door.host())
    }

    pub fn channel(&self) -> Phone {
        sss_test_phone::channel(self.door.host(), &self.certificate)
    }
}
