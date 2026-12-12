//! Shared by the app's tests: the whole program on the loopback address,
//! with a console the test can read and type at. Needs the core's
//! `test-peers` feature, which this crate's tests turn on.

#![allow(dead_code)]

use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use shitty_screen_share::{Parts, run};
use sss_core::desktop::Desktop;
use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_core::signal::Moment;
use sss_practice::PracticeDesktop;
use sss_shell_console::files::OwnFolder;
use sss_test_phone::{Phone, channel, read_frame};

/// The console's output, shared with the test.
#[derive(Clone, Default)]
pub struct Shown(Arc<Mutex<Vec<u8>>>);

impl Write for Shown {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Shown {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }

    /// Waits until the console has shown `wanted`, and gives all of it.
    pub fn wait_for(&self, wanted: &str) -> String {
        self.wait_for_times(wanted, 1)
    }

    /// Waits until the console has shown `wanted` at least `times` times.
    pub fn wait_for_times(&self, wanted: &str, times: usize) -> String {
        let give_up = Instant::now() + Duration::from_secs(8);
        while Instant::now() < give_up {
            if self.text().matches(wanted).count() >= times {
                return self.text();
            }
            thread::sleep(Duration::from_millis(10));
        }
        let shown = self.text();
        panic!("the console never showed {wanted:?} {times} times; it showed:\n{shown}");
    }
}

/// Lines typed at the console, fed by the test one at a time.
pub struct Typed {
    lines: Receiver<String>,
    waiting: Vec<u8>,
}

impl Read for Typed {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let got = self.fill_buf()?;
        let n = got.len().min(into.len());
        into[..n].copy_from_slice(&got[..n]);
        self.consume(n);
        Ok(n)
    }
}

impl BufRead for Typed {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.waiting.is_empty()
            && let Ok(line) = self.lines.recv()
        {
            self.waiting = format!("{line}\n").into_bytes();
        }
        Ok(&self.waiting)
    }

    fn consume(&mut self, n: usize) {
        self.waiting.drain(..n);
    }
}

pub struct Program {
    pub host: String,
    pub certificate: Vec<u8>,
    pub dir: PathBuf,
    pub shown: Shown,
    pub keys: Sender<String>,
    pub running: JoinHandle<io::Result<()>>,
}

pub fn start(name: &str) -> Program {
    start_with(name, Box::new(PracticeDesktop), 1)
}

/// Starts the program with a desktop of the test's choosing and a clock
/// that runs `speed` times as fast as the real one.
pub fn start_with(name: &str, desktop: Box<dyn Desktop>, speed: u32) -> Program {
    start_in(name, desktop, speed, None)
}

/// As `start_with`; with a passphrase, in open mode. The program's `host`
/// is then its address and port only, as ever: the passphrase is not part
/// of it.
pub fn start_in(
    name: &str,
    desktop: Box<dyn Desktop>,
    speed: u32,
    phrase: Option<Phrase>,
) -> Program {
    start_drawn(name, desktop, speed, phrase, false)
}

/// The same, saying whether the address is also drawn as a QR code.
#[allow(dead_code)]
pub fn start_drawn(
    name: &str,
    desktop: Box<dyn Desktop>,
    speed: u32,
    phrase: Option<Phrase>,
    qr: bool,
) -> Program {
    let dir = std::env::temp_dir().join(format!("sss-whole-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let folder = OwnFolder::at(dir.clone()).unwrap();
    let shown = Shown::default();
    let (keys, lines) = mpsc::channel();
    let began = Instant::now();
    let parts = Parts {
        desktop,
        folder,
        network: Net::new(Ipv4Addr::LOCALHOST, 8).unwrap(),
        port: 0,
        phrase,
        qr,
        code_seed: 7,
        typed: Box::new(Typed { lines, waiting: Vec::new() }),
        console: Box::new(shown.clone()),
        clock: Box::new(move || Moment(began.elapsed() * speed)),
        tick_every: Duration::from_millis(1000 / u64::from(speed)),
        when_asked_to_stop: Box::new(|_| Ok(())),
    };
    let running = thread::spawn(move || run(parts));
    let banner = shown.wait_for("Words:");
    let address = banner.split_once("https://").unwrap().1.lines().next().unwrap();
    let host = address.split('/').next().unwrap().to_owned();
    let certificate = fs::read(dir.join("certificate.pem")).unwrap();
    Program { host, certificate, dir, shown, keys, running }
}

impl Program {
    pub fn type_line(&self, line: &str) {
        self.keys.send(line.to_owned()).unwrap();
    }

    pub fn channel(&self) -> Phone {
        channel(&self.host, &self.certificate)
    }

    pub fn record(&self) -> String {
        fs::read_to_string(self.dir.join("record.log")).unwrap()
    }

    pub fn quit(self) {
        self.type_line("quit");
        self.running.join().unwrap().unwrap();
        fs::remove_dir_all(self.dir).unwrap();
    }
}

/// The next picture the phone is sent, skipping nothing else.
pub fn next_picture(phone: &mut Phone) -> Vec<u8> {
    let (kind, payload) = read_frame(phone);
    assert_eq!((kind, payload[0]), (2, 1), "expected a picture");
    payload[1..].to_vec()
}

/// Pictures until two in a row are the same: the screen has settled.
pub fn settled_picture(phone: &mut Phone) -> Vec<u8> {
    let mut last = next_picture(phone);
    for _ in 0..30 {
        let next = next_picture(phone);
        if next == last {
            return next;
        }
        last = next;
    }
    panic!("the practice screen never settled");
}
