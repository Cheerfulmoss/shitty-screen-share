//! The real program, started as the owner starts it: the command line, and
//! being asked by the system to stop.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use sss_test_phone::{channel, read_frame};

const PROGRAM: &str = env!("CARGO_BIN_EXE_shitty-screen-share");

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sss-real-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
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

/// Starts the program on the loopback address and gives it, with the
/// address it says it is listening on.
fn start(dir: &PathBuf, port: &str) -> (Child, String) {
    let mut program = Command::new(PROGRAM)
        .args(["--practice", "--network", "127.0.0.1/8", "--port", port])
        .env("XDG_CONFIG_HOME", dir)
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
    std::thread::spawn(move || shown.lines().for_each(drop));
    (program, host)
}

// Ruling R10, rows C2 and G3: Ctrl+C ends a live session the clean way: the
// phone is told, the record gets its lines, and the program ends by itself.
// BREAK: Ctrl+C kills the program with nothing told and nothing recorded.
#[test]
fn ctrl_c_ends_a_live_session_the_clean_way() {
    let dir = scratch("ctrl-c");
    let (mut program, host) = start(&dir, "18443");
    let own = dir.join("shitty-screen-share");
    let certificate = std::fs::read(own.join("certificate.pem")).unwrap();
    let mut phone = channel(&host, &certificate);
    assert_eq!(read_frame(&mut phone), (2, vec![2, 1]));
    program.stdin.as_mut().unwrap().write_all(b"allow\n").unwrap();
    assert_eq!(read_frame(&mut phone), (2, vec![2, 2]));
    assert_eq!(read_frame(&mut phone), (2, vec![2, 3]));

    let interrupted = Command::new("kill").args(["-INT", &program.id().to_string()]).status();
    assert!(interrupted.unwrap().success());
    let mut last = read_frame(&mut phone);
    while last.1.first() == Some(&1) {
        last = read_frame(&mut phone);
    }
    assert_eq!(last, (2, vec![2, 17]));
    assert_eq!(program.wait().unwrap().code(), Some(0));
    let record = std::fs::read_to_string(own.join("record.log")).unwrap();
    let lines: Vec<&str> = record.lines().collect();
    assert!(lines[lines.len() - 2].contains("ENDED 127.0.0.1 (Quit;"), "{record}");
    assert!(lines[lines.len() - 1].ends_with("STOPPING"), "{record}");
    std::fs::remove_dir_all(dir).unwrap();
}
