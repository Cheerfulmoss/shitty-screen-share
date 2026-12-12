//! The real program, started as the owner starts it: the command line, and
//! being asked by the system to stop (ruling R10, row C7).

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use sss_test_phone::{Phone, channel, read_frame};

const PROGRAM: &str = env!("CARGO_BIN_EXE_shitty-screen-share");

/// The program running on the loopback address. Killed when dropped, so a
/// failed test leaves nothing running.
struct Real {
    program: Child,
    host: String,
    own_folder: PathBuf,
    /// The console's output, when the test has chosen not to read it.
    unread: Option<BufReader<ChildStdout>>,
}

impl Drop for Real {
    fn drop(&mut self) {
        let _ = self.program.kill();
        let _ = self.program.wait();
        let _ = std::fs::remove_dir_all(self.own_folder.parent().unwrap());
    }
}

/// Starts the program on a port that is free right now. With `read_console`
/// its output is read and thrown away; without, nobody reads it.
fn start(name: &str, read_console: bool) -> Real {
    let dir = std::env::temp_dir().join(format!("sss-real-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let mut program = Command::new(PROGRAM)
        .args(["--practice", "--network", "127.0.0.1/8", "--port", &port.to_string()])
        .env("XDG_CONFIG_HOME", &dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut shown = BufReader::new(program.stdout.take().unwrap());
    let mut host = String::new();
    while host.is_empty() {
        let mut line = String::new();
        assert!(shown.read_line(&mut line).unwrap() > 0, "the program said nothing more");
        if let Some((_, address)) = line.split_once("https://") {
            host = address.trim().to_owned();
        }
    }
    let unread = if read_console {
        std::thread::spawn(move || shown.lines().for_each(drop));
        None
    } else {
        Some(shown)
    };
    Real { program, host, own_folder: dir.join("shitty-screen-share"), unread }
}

impl Real {
    fn type_line(&mut self, line: &str) {
        let _ = self.program.stdin.as_mut().unwrap().write_all(format!("{line}\n").as_bytes());
    }

    fn go_live(&mut self) -> Phone {
        let certificate = std::fs::read(self.own_folder.join("certificate.pem")).unwrap();
        let mut phone = channel(&self.host, &certificate);
        assert_eq!(read_frame(&mut phone), (2, vec![2, 1]));
        self.type_line("allow");
        assert_eq!(read_frame(&mut phone), (2, vec![2, 2]));
        assert_eq!(read_frame(&mut phone), (2, vec![2, 3]));
        phone
    }

    fn signal(&self, name: &str) {
        let sent = Command::new("kill").args([name, &self.program.id().to_string()]).status();
        assert!(sent.unwrap().success());
    }

    /// Waits for the program to end; gives its exit code and how long it
    /// took. A program still running after 20 seconds fails the test.
    fn ended(&mut self) -> (Option<i32>, Duration) {
        let began = Instant::now();
        while began.elapsed() < Duration::from_secs(20) {
            if let Some(status) = self.program.try_wait().unwrap() {
                return (status.code(), began.elapsed());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("the program was still running after 20 seconds");
    }

    fn last_record_lines(&self) -> Vec<String> {
        let record = std::fs::read_to_string(self.own_folder.join("record.log")).unwrap();
        let lines: Vec<&str> = record.lines().collect();
        lines.iter().rev().take(2).rev().map(|line| line.to_string()).collect()
    }

    /// Makes the program stand still: with nobody reading its console, it
    /// is made to say more than the pipe can hold, and waits there.
    fn stall(&mut self) {
        assert!(self.unread.is_some(), "the console is being read");
        for _ in 0..6_000 {
            self.type_line("nonsense");
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

/// The next status the phone is told, skipping pictures. Gives up after a
/// few seconds, so that a status that never comes fails the test.
fn next_status(phone: &mut Phone) -> u8 {
    let give_up = Instant::now() + Duration::from_secs(8);
    while Instant::now() < give_up {
        let (kind, payload) = read_frame(phone);
        if kind == 2 && payload[0] == 2 {
            return payload[1];
        }
    }
    panic!("no status came");
}

// Rule "fail loudly": a mistyped argument must not look like success.
// BREAK: arguments that are not understood print the help and report success.
#[test]
fn arguments_that_are_not_understood_fail() {
    let run = |arguments: &[&str]| Command::new(PROGRAM).args(arguments).output().unwrap();
    let wrong = run(&["--practise"]);
    assert_eq!(wrong.status.code(), Some(1));
    let said = String::from_utf8_lossy(&wrong.stderr);
    assert!(said.contains("--practise is not understood here"), "{said}");
    let help = run(&["--help"]);
    assert_eq!(help.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&help.stdout).contains("--practice"));
}

// Row C7: Ctrl+C, the system asking the program to end, and the terminal
// closing each end a live session the clean way: the phone is told, the
// record gets its lines, and the program ends by itself.
// BREAK: a signal kills the program with nothing told and nothing recorded.
#[test]
fn each_signal_ends_a_live_session_the_clean_way() {
    for name in ["-INT", "-TERM", "-HUP"] {
        let mut real = start(&format!("clean{name}"), true);
        let mut phone = real.go_live();
        real.signal(name);
        assert_eq!(next_status(&mut phone), 17, "{name}");
        assert_eq!(real.ended().0, Some(0), "{name}");
        let last = real.last_record_lines();
        assert!(last[0].contains("ENDED 127.0.0.1 (Quit;"), "{name}: {last:?}");
        assert!(last[1].ends_with("STOPPING"), "{name}: {last:?}");
    }
}

// Row C7: a closing terminal often sends its signal twice. Only a second
// Ctrl+C cuts the program off; a second of the others changes nothing.
// BREAK: any second signal cuts the program off in the middle of closing.
#[test]
fn a_signal_sent_twice_by_the_terminal_still_ends_cleanly() {
    for _ in 0..5 {
        let mut real = start("twice", true);
        let mut phone = real.go_live();
        real.signal("-HUP");
        real.signal("-HUP");
        assert_eq!(next_status(&mut phone), 17);
        assert_eq!(real.ended().0, Some(0));
        assert!(real.last_record_lines()[1].ends_with("STOPPING"));
    }
}

// Row C7, ruling R10: what has not finished within 3 seconds is cut off.
// The exit code is 130, the custom for a program ended by Ctrl+C.
// BREAK: a program that cannot close is left running.
#[test]
fn a_program_that_cannot_close_is_cut_off() {
    let mut real = start("stuck", false);
    real.stall();
    real.signal("-INT");
    let (code, took) = real.ended();
    assert_eq!(code, Some(130));
    assert!(took > Duration::from_millis(2_500) && took < Duration::from_secs(6), "{took:?}");
}

// Row C7: a second Ctrl+C does not wait for the 3 seconds.
// BREAK: a second Ctrl+C is ignored.
#[test]
fn a_second_ctrl_c_cuts_off_at_once() {
    let mut real = start("twice-c", false);
    real.stall();
    real.signal("-INT");
    std::thread::sleep(Duration::from_millis(300));
    real.signal("-INT");
    let (code, took) = real.ended();
    assert_eq!(code, Some(130));
    assert!(took < Duration::from_millis(1_500), "{took:?}");
}

// Law L3, row C5: when the console itself goes away, the session is ended
// the clean way all the same: the phone is told and the record closed.
// BREAK: a console that cannot be written to stops the program half way.
#[test]
fn a_console_that_goes_away_ends_the_session_cleanly() {
    let mut real = start("no-console", false);
    let mut phone = real.go_live();
    drop(real.unread.take());
    // Typed more than once: another test starting a program at the same
    // instant can hold this console open a moment longer, and one line
    // could then still be written. Once the program has gone, typing
    // fails without a word.
    for _ in 0..5 {
        real.type_line("nonsense");
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(next_status(&mut phone), 17);
    assert_eq!(real.ended().0, Some(0));
    assert!(real.last_record_lines()[1].ends_with("STOPPING"));
}

// Without the KDE part built in, the program says so and fails; it does
// not fall back to anything by itself.
// BREAK: a build without the KDE part shares the test card unasked.
#[cfg(not(feature = "kde"))]
#[test]
fn a_build_without_the_kde_part_says_so() {
    for arguments in [&["--network", "127.0.0.1/8"][..], &[], &["--port", "9000"]] {
        let run = Command::new(PROGRAM).args(arguments).output().unwrap();
        assert_eq!(run.status.code(), Some(1));
        let said = String::from_utf8_lossy(&run.stderr);
        assert!(said.contains("this build has no KDE part: only --practice works"), "{said}");
        // The program built for these tests answers this computer itself,
        // and must say so whenever it starts; it says nothing else.
        let shown = String::from_utf8_lossy(&run.stdout);
        let test_build = "TEST BUILD: this program also answers this computer itself.\n";
        assert_eq!(shown, test_build, "{arguments:?}");
    }
}

// Design 06, row Q1: the address is drawn as a QR code only on a terminal.
// Here the program's output is a pipe, and no code is drawn into it.
// BREAK: escape codes and block characters go into a file or a pipe.
#[test]
fn no_code_is_drawn_where_the_console_is_not_a_terminal() {
    let mut real = start("no-code", false);
    real.type_line("quit");
    assert_eq!(real.ended().0, Some(0));
    let mut rest = String::new();
    real.unread.take().unwrap().read_to_string(&mut rest).unwrap();
    assert!(rest.contains("Words: allow, deny, stop, quit."), "{rest}");
    assert!(!rest.contains('\x1b') && !rest.contains('\u{2588}'), "{rest}");
}
