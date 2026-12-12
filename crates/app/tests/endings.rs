//! Design 01, rows B5, C2, C3 and "Numbers", at the level of the whole
//! program: the things only the app can get wrong, watched from outside
//! with a desktop that tells the test what was done to it.

mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use common::{next_picture, start, start_with};
use sss_core::desk::PassedInput;
use sss_core::desktop::{Declined, Desktop, Hands, Opened, Screen};
use sss_core::frame::{Frame, Layout};
use sss_core::tuning::FRAMES_PER_SECOND;
use sss_test_phone::{Phone, read_frame};

/// What the test can see of the watched desktop, and tell it to do.
#[derive(Default)]
struct Watch {
    closed: AtomicBool,
    screen_gone: AtomicBool,
}

struct Watched(Arc<Watch>);

impl Desktop for Watched {
    fn open(&mut self) -> Result<Opened, Declined> {
        Ok(Opened {
            screen: Box::new(Watched(self.0.clone())),
            hands: Box::new(Watched(self.0.clone())),
        })
    }
}

impl Screen for Watched {
    fn next_frame(&mut self) -> Option<Frame> {
        let over =
            self.0.closed.load(Ordering::SeqCst) || self.0.screen_gone.load(Ordering::SeqCst);
        (!over).then(|| Frame::new(8, 8, Layout::Rgbx, vec![90; 256]).unwrap())
    }
}

impl Hands for Watched {
    fn apply(&mut self, _input: PassedInput) {}

    fn close(self: Box<Self>) {
        self.0.closed.store(true, Ordering::SeqCst);
    }
}

/// Reads frames until a status comes, and gives its code. Gives up after a
/// while, so that a status that never comes fails the test.
fn next_status(phone: &mut Phone) -> u8 {
    let give_up = Instant::now() + Duration::from_secs(8);
    while Instant::now() < give_up {
        let (kind, payload) = read_frame(phone);
        assert_eq!(kind, 2, "expected a message, got frame kind {kind}");
        if payload[0] == 2 {
            return payload[1];
        }
    }
    panic!("no status came");
}

fn go_live(program: &common::Program) -> Phone {
    let mut phone = program.channel();
    assert_eq!(next_status(&mut phone), 1);
    program.type_line("allow");
    assert_eq!(next_status(&mut phone), 2);
    assert_eq!(next_status(&mut phone), 3);
    phone
}

// Row C3: stopping closes the desktop itself, not only the connection.
// BREAK: the app drops the desktop's hands without closing the session.
#[test]
fn stopping_closes_the_desktop() {
    let watch = Arc::new(Watch::default());
    let program = start_with("closes", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    assert!(!watch.closed.load(Ordering::SeqCst));
    program.type_line("stop");
    assert_eq!(next_status(&mut phone), 12);
    assert!(watch.closed.load(Ordering::SeqCst), "the desktop was left open");
    program.quit();
}

// Row C2: when the desktop itself ends the share, the session ends and the
// phone is told.
// BREAK: the screen ending is never reported to the desk.
#[test]
fn the_desktop_ending_the_share_ends_the_session() {
    let watch = Arc::new(Watch::default());
    let program = start_with("gone", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    watch.screen_gone.store(true, Ordering::SeqCst);
    assert_eq!(next_status(&mut phone), 14);
    program.shown.wait_for("ended. Screen sharing was stopped.");
    assert!(watch.closed.load(Ordering::SeqCst), "the desktop was left open");
    program.quit();
}

// Row B5: a request nobody answers runs out. The clock here runs 100 times
// as fast, so the 60 seconds take 0.6.
// BREAK: the app never tells the desk that time has passed.
#[test]
fn a_request_nobody_answers_runs_out_in_the_running_program() {
    let program = start_with("timeout", Box::new(Watched(Arc::default())), 100);
    let mut phone = program.channel();
    assert_eq!(next_status(&mut phone), 1);
    let began = Instant::now();
    assert_eq!(next_status(&mut phone), 11);
    let took = began.elapsed();
    assert!(took > Duration::from_millis(400) && took < Duration::from_secs(3), "{took:?}");
    program.shown.wait_for("Nobody answered in time.");
    program.quit();
}

// "Numbers": at most 15 pictures a second. The watched screen has a tiny
// frame ready at once, every time, so without the limit there would be
// hundreds a second.
// BREAK: the app sends pictures as fast as the screen gives them.
#[test]
fn pictures_come_no_faster_than_the_limit() {
    assert_eq!(FRAMES_PER_SECOND, 15);
    let program = start_with("rate", Box::new(Watched(Arc::default())), 1);
    let mut phone = go_live(&program);
    next_picture(&mut phone);
    let began = Instant::now();
    let mut count = 0;
    while began.elapsed() < Duration::from_secs(1) {
        next_picture(&mut phone);
        count += 1;
    }
    assert!((8..=17).contains(&count), "{count} pictures in one second");
    program.quit();
}

// Row C2: quit tells the phone before the program goes.
// BREAK: the program exits before the last message has left.
#[test]
fn quit_tells_the_phone_before_the_program_goes() {
    let program = start("quit");
    let mut phone = go_live(&program);
    program.type_line("quit");
    assert_eq!(next_status(&mut phone), 17);
    assert_eq!(read_frame(&mut phone), (8, vec![0x03, 0xE8]));
    let record_file = program.dir.join("record.log");
    program.running.join().unwrap().unwrap();
    let record = std::fs::read_to_string(record_file).unwrap();
    assert!(record.lines().last().unwrap().ends_with("STOPPING"), "{record}");
}

// Law L3: when the keyboard goes away, nobody can stop a session any more,
// so the session is ended and the program closes.
// BREAK: a live session carries on after the typing has ended.
#[test]
fn the_keyboard_going_away_ends_everything() {
    let program = start("no-keys");
    let mut phone = go_live(&program);
    drop(program.keys);
    assert_eq!(next_status(&mut phone), 17);
    program.running.join().unwrap().unwrap();
}
