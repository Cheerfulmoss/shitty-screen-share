//! Design 05: open mode, through the whole program.

mod common;

use std::io;
use std::net::Ipv4Addr;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use common::*;
use shitty_screen_share::{Parts, run};
use sss_core::desktop::{Declined, Desktop, Opened, Withdrawal};
use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_core::signal::Moment;
use sss_practice::PracticeDesktop;
use sss_shell_console::files::OwnFolder;
use sss_test_phone::{ask, channel_at, channel_request, page_request, read_frame};

/// A practice desktop that counts how often it is asked to open, or that
/// says no.
struct Counted {
    opens: Arc<AtomicU32>,
    says_no: bool,
}

impl Desktop for Counted {
    fn open(&mut self, withdrawal: &Withdrawal) -> Result<Opened, Declined> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        if self.says_no {
            return Err(Declined("nobody said yes".into()));
        }
        PracticeDesktop.open(withdrawal)
    }
}

// Rows O2 to O7, through the running program. The desktop is asked once
// when the program starts, before any phone. The console shows the
// address with the passphrase. A phone without the passphrase is told
// nothing; one with it is live with nobody typing `allow`. The record
// says open mode and by passphrase, and never the passphrase.
// BREAK: open mode waits for someone at the computer, or lets in a phone
// without the passphrase.
#[test]
fn in_open_mode_the_passphrase_lets_a_phone_in_and_nothing_else_does() {
    let phrase = Phrase::from_numbers([9, 8, 7, 6, 5, 4]);
    let words = phrase.words().to_owned();
    let opens = Arc::new(AtomicU32::new(0));
    let desktop = Counted { opens: opens.clone(), says_no: false };
    let program = start_in("open", Box::new(desktop), 1, Some(phrase));
    assert_eq!(opens.load(Ordering::SeqCst), 1, "the desktop is asked once, at the start");
    let shown = program.shown.text();
    assert!(shown.contains("OPEN MODE"), "{shown}");
    assert!(shown.contains(&format!("https://{}/{words}\n", program.host)), "{shown}");
    assert!(shown.contains("Words: stop, open, quit."), "{shown}");
    assert!(!shown.contains('\u{2588}'), "no code is drawn unless asked for: {shown}");

    let (host, certificate) = (&program.host, &program.certificate);
    for without in [page_request(host), channel_request(host, "/channel")] {
        assert_eq!(ask(host, certificate, &without), "");
    }
    let page = format!("GET /{words} HTTP/1.1\r\nHost: {host}\r\n\r\n");
    assert!(ask(host, certificate, &page).starts_with("HTTP/1.1 200 OK\r\n"));

    let mut phone = channel_at(host, certificate, &format!("/{words}/channel"));
    for status in [1, 2, 3] {
        assert_eq!(read_frame(&mut phone), (2, vec![2, status]));
    }
    assert_eq!(next_picture(&mut phone)[8..10], [0xFF, 0xD8]);
    assert_eq!(opens.load(Ordering::SeqCst), 2);
    program.type_line("stop");
    let mut last = read_frame(&mut phone);
    while last.1.first() == Some(&1) {
        last = read_frame(&mut phone);
    }
    assert_eq!(last, (2, vec![2, 12]));
    // Stopped, the door is shut even to the passphrase, until it is
    // opened again from the computer (R17).
    program.shown.wait_for("Type open to let phones in again.");
    let mut back = channel_at(host, certificate, &format!("/{words}/channel"));
    assert_eq!(read_frame(&mut back), (2, vec![2, 12]));
    program.type_line("open");
    program.shown.wait_for("let in again");
    let mut again = channel_at(host, certificate, &format!("/{words}/channel"));
    assert_eq!(read_frame(&mut again), (2, vec![2, 1]));

    let record = program.record();
    assert!(record.contains("in OPEN MODE"), "{record}");
    assert!(record.contains("(open mode: by its passphrase)"), "{record}");
    assert!(record.contains("(NoPhrase)"), "{record}");
    // Looked at now, after the sessions: the words were shown once, at the
    // start, and are nowhere in the record.
    let shown = program.shown.text();
    assert!(!record.contains(&words) && shown.matches(&words).count() == 1, "{shown}");
    program.quit();
}

// Row O7: open mode needs the screen shared from the start, by the person
// who starts the program. If the desktop says no then, the program does
// not start at all: it never opens its door.
// BREAK: open mode starts without a shared screen, to ask a dialog later
// when nobody is there.
#[test]
fn open_mode_does_not_start_without_the_screen_shared() {
    let dir = std::env::temp_dir().join(format!("sss-open-no-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let opens = Arc::new(AtomicU32::new(0));
    let failed = run(Parts {
        desktop: Box::new(Counted { opens: opens.clone(), says_no: true }),
        folder: OwnFolder::at(dir.clone()).unwrap(),
        network: Net::new(Ipv4Addr::LOCALHOST, 8).unwrap(),
        port: 0,
        phrase: Some(Phrase::from_numbers([1, 1, 1, 1, 1, 1])),
        qr: false,
        code_seed: 7,
        typed: Box::new(io::empty()),
        console: Box::new(io::sink()),
        clock: Box::new(|| Moment(Duration::ZERO)),
        tick_every: Duration::from_secs(1),
        when_asked_to_stop: Box::new(|_| Ok(())),
    });
    let why = failed.unwrap_err().to_string();
    assert_eq!(why, "open mode needs the screen shared from the start: nobody said yes");
    assert_eq!(opens.load(Ordering::SeqCst), 1);
    assert!(!dir.join("certificate.pem").exists(), "the door was got ready all the same");
}

/// A desktop whose question nobody answers: it waits until the question
/// is taken back.
struct Unanswered;

impl Desktop for Unanswered {
    fn open(&mut self, withdrawal: &Withdrawal) -> Result<Opened, Declined> {
        while !withdrawal.is_withdrawn() {
            std::thread::sleep(Duration::from_millis(5));
        }
        Err(Declined("the question was withdrawn".into()))
    }
}

// Asked to stop (Ctrl+C) while the desktop's question is still up at an
// open-mode start, the program takes the question back and ends at once,
// with nothing opened and without calling it a fault.
// BREAK: Ctrl+C at the question does nothing until the program is killed.
#[test]
fn asked_to_stop_at_the_first_question_the_program_just_ends() {
    let dir = std::env::temp_dir().join(format!("sss-open-stop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let began = Instant::now();
    let ended = run(Parts {
        desktop: Box::new(Unanswered),
        folder: OwnFolder::at(dir.clone()).unwrap(),
        network: Net::new(Ipv4Addr::LOCALHOST, 8).unwrap(),
        port: 0,
        phrase: Some(Phrase::from_numbers([1, 1, 1, 1, 1, 1])),
        qr: false,
        code_seed: 7,
        typed: Box::new(io::empty()),
        console: Box::new(io::sink()),
        clock: Box::new(|| Moment(Duration::ZERO)),
        tick_every: Duration::from_secs(1),
        // The signal comes a moment after the program has started.
        when_asked_to_stop: Box::new(|stop| {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                stop();
            });
            Ok(())
        }),
    });
    assert!(ended.is_ok(), "{:?}", ended.err());
    assert!(began.elapsed() < Duration::from_secs(2));
    assert!(!dir.join("certificate.pem").exists() && !dir.join("record.log").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

// Design 06, row Q1: where the console is a terminal, the address is also
// drawn as a QR code, between the address and the words that can be
// typed: the code of exactly the address shown, passphrase and all.
// BREAK: the code drawn leads somewhere other than the address shown.
#[test]
fn the_address_is_also_drawn_as_a_code_when_asked() {
    let phrase = Phrase::from_numbers([1, 2, 3, 4, 5, 6]);
    let address = |program: &Program| format!("https://{}/{}", program.host, phrase.words());
    let phrase = Some(Phrase::from_numbers([1, 2, 3, 4, 5, 6]));
    let program = start_drawn("code", Box::new(PracticeDesktop), 1, phrase, true);
    let code = sss_shell_console::code::code_of(&address(&program)).unwrap().join("\n");
    let expected = format!("open  {}\n{code}\nWords: stop, open, quit.", address(&program));
    let shown = program.shown.text();
    assert!(shown.contains(&expected), "{shown}");
    program.type_line("quit");

    let program = start_drawn("code-plain", Box::new(PracticeDesktop), 1, None, true);
    let plain = format!("https://{}", program.host);
    let code = sss_shell_console::code::code_of(&plain).unwrap().join("\n");
    let expected = format!("open  {plain}\n{code}\nWords: allow, deny, stop, quit.");
    assert!(program.shown.text().contains(&expected));
    program.type_line("quit");
}
