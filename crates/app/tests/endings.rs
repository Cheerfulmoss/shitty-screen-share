//! Design 01, rows B5, C2, C3 and "Numbers", at the level of the whole
//! program: the things only the app can get wrong, watched from outside
//! with a desktop that tells the test what was done to it.

use std::io::Write;
mod common;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use common::{next_picture, start, start_with};
use sss_core::desk::PassedInput;
use sss_core::desktop::{Declined, Desktop, Hands, Opened, Screen, ScreenOver, Withdrawal};
use sss_core::frame::{Frame, Layout};
use sss_core::tuning::FRAMES_PER_SECOND;
use sss_test_phone::{Phone, read_any_frame, read_asked, read_frame, send_message};

/// What the test can see of the watched desktop, and tell it to do.
#[derive(Default)]
struct Watch {
    closed: AtomicBool,
    screen_gone: AtomicBool,
    /// While set, nobody answers the desktop's question.
    nobody_answers: AtomicBool,
    /// How many questions were taken back.
    withdrawn: AtomicU32,
    /// What the desktop's parts are to get wrong.
    screen_fails: AtomicBool,
    hands_fail: AtomicBool,
    slow_hands: AtomicBool,
    close_fails: AtomicBool,
    /// How many inputs reached the hands.
    applied: AtomicU32,
}

struct Watched(Arc<Watch>);

impl Desktop for Watched {
    fn open(&mut self, withdrawal: &Withdrawal) -> Result<Opened, Declined> {
        while self.0.nobody_answers.load(Ordering::SeqCst) {
            if withdrawal.is_withdrawn() {
                self.0.withdrawn.fetch_add(1, Ordering::SeqCst);
                return Err(Declined("the question was withdrawn".into()));
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        Ok(Opened {
            screen: Box::new(Watched(self.0.clone())),
            hands: Box::new(Watched(self.0.clone())),
        })
    }
}

impl Screen for Watched {
    fn next_frame(&mut self) -> Result<Frame, ScreenOver> {
        if self.0.screen_fails.load(Ordering::SeqCst) {
            return Err(ScreenOver(Some("the frames went wrong".into())));
        }
        if self.0.closed.load(Ordering::SeqCst) || self.0.screen_gone.load(Ordering::SeqCst) {
            return Err(ScreenOver(None));
        }
        Ok(Frame::new(8, 8, Layout::Rgbx, vec![90; 256]).unwrap())
    }
}

impl Hands for Watched {
    fn apply(&mut self, _input: PassedInput) -> Result<(), String> {
        self.0.applied.fetch_add(1, Ordering::SeqCst);
        if self.0.slow_hands.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(50));
        }
        if self.0.hands_fail.load(Ordering::SeqCst) {
            return Err("the pointer went wrong".into());
        }
        Ok(())
    }

    fn close(self: Box<Self>) -> Result<(), String> {
        self.0.closed.store(true, Ordering::SeqCst);
        if self.0.close_fails.load(Ordering::SeqCst) {
            return Err("no word from the desktop".into());
        }
        Ok(())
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
    program.type_line(&read_asked(&mut phone));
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

// "Numbers" and design 06, row M6: at most 30 pictures a second. The watched screen has a tiny
// frame ready at once, every time, so without the limit there would be
// hundreds a second.
// BREAK: the app sends pictures as fast as the screen gives them.
#[test]
fn pictures_come_no_faster_than_the_limit() {
    assert_eq!(FRAMES_PER_SECOND, 30);
    let program = start_with("rate", Box::new(Watched(Arc::default())), 1);
    let mut phone = go_live(&program);
    next_picture(&mut phone);
    let began = Instant::now();
    let mut count = 0;
    while began.elapsed() < Duration::from_secs(1) {
        next_picture(&mut phone);
        count += 1;
    }
    assert!((18..=33).contains(&count), "{count} pictures in one second");
    program.quit();
}

// A phone that does not say it has a picture is sent the next only after
// half a second: on slow Wi-Fi pictures must not queue up unseen. This
// phone answers nothing, and gets two or three in 1.2 seconds, not 36.
// BREAK: pictures are sent whether or not the phone has taken the last.
#[test]
fn a_phone_that_has_not_answered_is_sent_no_further_picture() {
    let program = start_with("no-pong", Box::new(Watched(Arc::default())), 1);
    let mut phone = go_live(&program);
    let (began, mut count) = (Instant::now(), 0);
    while began.elapsed() < Duration::from_millis(1200) {
        let (kind, payload) = read_any_frame(&mut phone);
        count += usize::from(kind == 2 && payload[0] == 1);
    }
    assert!((2..=4).contains(&count), "{count} pictures in 1.2 seconds");
    program.quit();
}

// Only the answer to the picture just sent frees the next one. A phone
// that answers every question with a bare answer, as it would the
// question whether it is still there, or late for an earlier picture, is
// sent no more than one that answers nothing.
// BREAK: any answer at all frees the next picture, so that after one slow
// moment pictures pile up again.
#[test]
fn an_answer_that_is_not_for_the_last_picture_frees_nothing() {
    let program = start_with("other-pong", Box::new(Watched(Arc::default())), 1);
    let mut phone = go_live(&program);
    let (began, mut count) = (Instant::now(), 0);
    while began.elapsed() < Duration::from_millis(1200) {
        let (kind, payload) = read_any_frame(&mut phone);
        count += usize::from(kind == 2 && payload[0] == 1);
        if kind == 9 {
            phone.write_all(&[0x8A, 0x80, 0, 0, 0, 0]).unwrap();
        }
    }
    assert!((2..=4).contains(&count), "{count} pictures in 1.2 seconds");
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

// Design 02, row K7: when nobody answers the desktop's own question within
// the 60 seconds, the question is taken back, and the desktop is free to
// be asked again by the next session. The clock runs 100 times as fast.
// BREAK: an unanswered question is left standing when its session ends.
#[test]
fn a_question_nobody_answers_is_taken_back() {
    let watch = Arc::new(Watch::default());
    watch.nobody_answers.store(true, Ordering::SeqCst);
    let program = start_with("unanswered", Box::new(Watched(watch.clone())), 100);
    let mut phone = program.channel();
    program.type_line(&read_asked(&mut phone));
    assert_eq!(next_status(&mut phone), 2);
    assert_eq!(next_status(&mut phone), 11);
    let give_up = Instant::now() + Duration::from_secs(8);
    while watch.withdrawn.load(Ordering::SeqCst) == 0 && Instant::now() < give_up {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(watch.withdrawn.load(Ordering::SeqCst), 1);
    // The desktop is not stuck behind the old question.
    watch.nobody_answers.store(false, Ordering::SeqCst);
    let mut again = go_live(&program);
    program.type_line("stop");
    assert_eq!(next_status(&mut again), 12);
    // The program took the question back itself, and has said how the
    // session ended; it does not also say the desktop declined.
    assert!(!program.shown.text().contains("was not shared"), "{}", program.shown.text());
    program.quit();
}

// Design 02, row K9: hands that fail can do no more. The session ends, the
// desktop is closed, the reason is shown, and no later input reaches them.
// BREAK: an input the desktop did not take is passed over in silence.
#[test]
fn hands_that_fail_end_the_session() {
    let watch = Arc::new(Watch::default());
    let program = start_with("hands", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    watch.hands_fail.store(true, Ordering::SeqCst);
    send_message(&mut phone, &[1, 0, 0, 0, 0]);
    assert_eq!(next_status(&mut phone), 14);
    program.shown.wait_for("The desktop did not take an input: the pointer went wrong");
    assert!(watch.closed.load(Ordering::SeqCst), "the desktop was left open");
    assert_eq!(watch.applied.load(Ordering::SeqCst), 1);
    program.quit();
}

// Design 02, row K5: when the screen ends because something went wrong,
// the person at the computer is told what, before being told it ended.
// BREAK: the reason a screen ended is thrown away.
#[test]
fn a_screen_that_fails_says_why() {
    let watch = Arc::new(Watch::default());
    let program = start_with("screen", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    watch.screen_fails.store(true, Ordering::SeqCst);
    assert_eq!(next_status(&mut phone), 14);
    let shown = program.shown.wait_for("ended. Screen sharing was stopped.");
    let why = shown.find("The screen share: the frames went wrong").expect("no reason shown");
    assert!(why < shown.find("ended. Screen sharing was stopped.").unwrap());
    program.quit();
}

// Design 02, row K6: a desktop that does not confirm closing is not taken
// on trust: the person at the computer is told to quit the program.
// BREAK: a close the desktop did not confirm is passed over in silence.
#[test]
fn a_close_the_desktop_does_not_confirm_is_told() {
    let watch = Arc::new(Watch::default());
    watch.close_fails.store(true, Ordering::SeqCst);
    let program = start_with("unconfirmed", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    program.type_line("stop");
    assert_eq!(next_status(&mut phone), 12);
    program.shown.wait_for(
        "Closing the screen share: no word from the desktop. Quit this program to be sure",
    );
    program.quit();
}

// Law L3: `stop` is not kept waiting by a phone that sends faster than
// the desktop takes input. Here 2,000 presses arrive at once and each
// takes the desktop 50 ms, 100 seconds in all, and over 3 seconds even for
// the 64 that may wait in line; `stop` still ends the session within 1,
// and the presses not yet done never reach the desktop.
// BREAK: a word typed at the computer waits its turn behind the phone.
#[test]
fn stop_goes_ahead_of_a_phone_that_floods() {
    let watch = Arc::new(Watch::default());
    watch.slow_hands.store(true, Ordering::SeqCst);
    let program = start_with("flood", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    for _ in 0..2000 {
        send_message(&mut phone, &[2, 0, 0, 0, 0]);
    }
    std::thread::sleep(Duration::from_millis(200));
    let typed = Instant::now();
    program.type_line("stop");
    assert_eq!(next_status(&mut phone), 12);
    assert!(typed.elapsed() < Duration::from_secs(1), "stop took {:?}", typed.elapsed());
    // One let-up of the held button, and nothing after the close.
    let done = watch.applied.load(Ordering::SeqCst);
    assert!(done < 50, "{done} inputs reached the desktop");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(watch.applied.load(Ordering::SeqCst), done);
    program.quit();
}

// Design 03, rows S1 and S3, through the running program: a scroll from a
// live phone reaches the desktop's hands, and one outside what fingers can
// move ends the session as any message not understood does.
// BREAK: a scroll never reaches the desktop, or a wild one is let through.
#[test]
fn a_scroll_reaches_the_desktop_and_a_wild_one_ends_the_session() {
    let watch = Arc::new(Watch::default());
    let program = start_with("scroll", Box::new(Watched(watch.clone())), 1);
    let mut phone = go_live(&program);
    send_message(&mut phone, &[4, 0, 0, 0x07, 0xD0]);
    let give_up = Instant::now() + Duration::from_secs(8);
    while watch.applied.load(Ordering::SeqCst) == 0 && Instant::now() < give_up {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(watch.applied.load(Ordering::SeqCst), 1);
    send_message(&mut phone, &[4, 0x27, 0x11, 0, 0]);
    assert_eq!(next_status(&mut phone), 16);
    assert_eq!(watch.applied.load(Ordering::SeqCst), 1);
    program.quit();
}

// A record that can no longer be written must not drop a session where it
// stands: the ending is carried through, the phone is told, and the
// program then closes as if `quit` had been typed, saying why.
// BREAK: a full disk kills the program mid-session without a word.
#[test]
fn a_record_that_cannot_be_written_ends_the_program_cleanly() {
    let program = start("no-record");
    let mut phone = go_live(&program);
    let record = program.dir.join("record.log");
    std::fs::remove_file(&record).unwrap();
    std::fs::create_dir(&record).unwrap();
    program.type_line("stop");
    assert_eq!(next_status(&mut phone), 12);
    program.running.join().unwrap().unwrap();
    program.shown.wait_for("The record cannot be written");
}
