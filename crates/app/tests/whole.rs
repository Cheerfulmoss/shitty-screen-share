//! Design 01, "What the owner will see": the whole path, from the phone's
//! first request to the pointer and back, with the practice desktop in
//! place of KDE. Runs over real HTTPS on the loopback address, so it needs
//! the core's `test-peers` feature, which this crate's tests turn on.

use std::fs;
use std::io::{self, BufRead, Read, Write};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use shitty_screen_share::{Parts, run};
use sss_core::peer::Net;
use sss_practice::PracticeDesktop;
use sss_shell_console::files::OwnFolder;
use sss_test_phone::{Phone, ask, channel, page_request, read_frame, send_message};

/// The console's output, shared with the test.
#[derive(Clone, Default)]
struct Shown(Arc<Mutex<Vec<u8>>>);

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
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }

    /// Waits until the console has shown `wanted`, and gives all of it.
    fn wait_for(&self, wanted: &str) -> String {
        self.wait_for_times(wanted, 1)
    }

    /// Waits until the console has shown `wanted` at least `times` times.
    fn wait_for_times(&self, wanted: &str, times: usize) -> String {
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
struct Typed {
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
        if self.waiting.is_empty() {
            if let Ok(line) = self.lines.recv() {
                self.waiting = format!("{line}\n").into_bytes();
            }
        }
        Ok(&self.waiting)
    }

    fn consume(&mut self, n: usize) {
        self.waiting.drain(..n);
    }
}

struct Program {
    host: String,
    certificate: Vec<u8>,
    dir: PathBuf,
    shown: Shown,
    keys: Sender<String>,
    running: JoinHandle<io::Result<()>>,
}

fn start(name: &str) -> Program {
    let dir = std::env::temp_dir().join(format!("sss-whole-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let folder = OwnFolder::at(dir.clone()).unwrap();
    let shown = Shown::default();
    let (keys, lines) = mpsc::channel();
    let parts = Parts {
        desktop: Box::new(PracticeDesktop),
        folder,
        network: Net::new(Ipv4Addr::LOCALHOST, 8).unwrap(),
        port: 0,
        typed: Box::new(Typed {
            lines,
            waiting: Vec::new(),
        }),
        console: Box::new(shown.clone()),
    };
    let running = thread::spawn(move || run(parts));
    let banner = shown.wait_for("Words:");
    let host = banner
        .split_once("https://")
        .unwrap()
        .1
        .lines()
        .next()
        .unwrap()
        .to_owned();
    let certificate = fs::read(dir.join("certificate.pem")).unwrap();
    Program {
        host,
        certificate,
        dir,
        shown,
        keys,
        running,
    }
}

impl Program {
    fn type_line(&self, line: &str) {
        self.keys.send(line.to_owned()).unwrap();
    }

    fn channel(&self) -> Phone {
        channel(&self.host, &self.certificate)
    }

    fn record(&self) -> String {
        fs::read_to_string(self.dir.join("record.log")).unwrap()
    }

    fn quit(self) {
        self.type_line("quit");
        self.running.join().unwrap().unwrap();
        fs::remove_dir_all(self.dir).unwrap();
    }
}

/// The next picture the phone is sent, skipping nothing else.
fn next_picture(phone: &mut Phone) -> Vec<u8> {
    let (kind, payload) = read_frame(phone);
    assert_eq!((kind, payload[0]), (2, 1), "expected a picture");
    payload[1..].to_vec()
}

/// Pictures until two in a row are the same: the screen has settled.
fn settled_picture(phone: &mut Phone) -> Vec<u8> {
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

// "What the owner will see", steps 1 to 7, and rows B2 to B4, C2, G1, G3.
// BREAK: the app applies input or sends pictures without the desk's word,
// or leaves an action of the desk undone.
#[test]
fn a_whole_session_from_request_to_stop() {
    let program = start("session");
    assert!(program.host.starts_with("127.0.0.1:"));
    let page = ask(
        &program.host,
        &program.certificate,
        &page_request(&program.host),
    );
    assert!(page.starts_with("HTTP/1.1 200 OK"), "{page}");

    let mut phone = program.channel();
    assert_eq!(read_frame(&mut phone), (2, vec![2, 1]));
    let console = program.shown.wait_for("allow or deny");
    assert!(
        console.contains("127.0.0.1 asks to see and control this screen"),
        "{console}"
    );

    // Input before approval changes nothing and brings no picture.
    send_message(&mut phone, &[2, 0x09, 0xC4, 0x1D, 0x4C]);
    program.type_line("allow");
    assert_eq!(read_frame(&mut phone), (2, vec![2, 2]));
    assert_eq!(read_frame(&mut phone), (2, vec![2, 3]));
    program.shown.wait_for("LIVE");

    let untouched = settled_picture(&mut phone);
    assert_eq!(untouched[..2], [0xFF, 0xD8]);
    // Press at a quarter across and three quarters down: the dot moves and
    // turns green, so the picture changes and then settles again.
    send_message(&mut phone, &[2, 0x09, 0xC4, 0x1D, 0x4C]);
    let give_up = Instant::now() + Duration::from_secs(8);
    let mut pressed = next_picture(&mut phone);
    while pressed == untouched {
        assert!(
            Instant::now() < give_up,
            "the press never showed on the screen"
        );
        pressed = next_picture(&mut phone);
    }
    // The early press did not reach the dot: releasing in the middle gives
    // back exactly the picture from before any input.
    send_message(&mut phone, &[3, 0x13, 0x88, 0x13, 0x88]);
    let mut released = next_picture(&mut phone);
    while released != untouched {
        assert!(
            Instant::now() < give_up,
            "the release never showed on the screen"
        );
        released = next_picture(&mut phone);
    }

    program.type_line("stop");
    let mut last = read_frame(&mut phone);
    while last.1.first() == Some(&1) {
        last = read_frame(&mut phone);
    }
    assert_eq!(last, (2, vec![2, 12]));
    assert_eq!(read_frame(&mut phone), (8, vec![0x03, 0xE8]));
    program.shown.wait_for("ended. Stopped here.");

    let record = program.record();
    let events: Vec<&str> = record
        .lines()
        .map(|l| l.split(' ').nth(2).unwrap())
        .collect();
    assert_eq!(
        events,
        ["LISTENING", "PAGE", "ASKED", "ALLOWED", "LIVE", "ENDED"],
        "{record}"
    );
    assert!(record.contains("inputs before live: 1;"), "{record}");
    let mut names: Vec<_> = fs::read_dir(&program.dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(names, ["certificate.pem", "key.pem", "record.log"]);
    program.quit();
}

// Rows B5, B6, B7: deny, a second phone, and asking again.
// BREAK: the app lets a second phone in, or reuses an earlier approval.
#[test]
fn deny_busy_and_asking_again() {
    let program = start("again");
    let mut first = program.channel();
    assert_eq!(read_frame(&mut first), (2, vec![2, 1]));
    let mut second = program.channel();
    assert_eq!(read_frame(&mut second), (2, vec![2, 15]));
    assert_eq!(read_frame(&mut second), (8, vec![0x03, 0xE8]));
    program.type_line("deny");
    assert_eq!(read_frame(&mut first), (2, vec![2, 10]));
    program.shown.wait_for("denied.");

    let mut third = program.channel();
    assert_eq!(read_frame(&mut third), (2, vec![2, 1]));
    let console = program.shown.text();
    assert_eq!(
        console.matches("asks to see and control").count(),
        2,
        "{console}"
    );
    // Nothing was approved this time: no picture comes, only the question.
    program.type_line("nonsense");
    program
        .shown
        .wait_for_times("Words: allow, deny, stop, quit.", 2);
    drop(third);
    program.shown.wait_for("ended. The phone left.");
    let record = program.record();
    assert!(record.contains("BUSY 127.0.0.1"), "{record}");
    assert!(!record.contains("LIVE"), "{record}");
    program.quit();
}
