//! Design 01, rows C1 and G1 to G3: the console's words and own files.

use std::fs;
use std::io::Cursor;
use std::net::Ipv4Addr;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::mpsc;

use sss_core::console::Word;
use sss_core::peer::{LanPeer, Net};
use sss_core::record::{Ending, Line};
use sss_core::signal::{Shown, Stage};
use sss_shell_console::files::OwnFolder;
use sss_shell_console::prompt::read_words;
use sss_shell_console::wording::wording;

fn peer() -> LanPeer {
    let nets = [Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()];
    LanPeer::admit("192.168.20.198".parse().unwrap(), &nets).unwrap()
}

/// A fresh, empty folder for one test.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("sss-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn names_in(dir: &PathBuf) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

// Row C1: the question names the phone and says what to type.
// BREAK: the question leaves out the phone's address.
#[test]
fn the_question_names_the_phone() {
    let text = wording(Shown::Question(peer()));
    assert!(text.contains("192.168.20.198 asks to see and control this screen"), "{text}");
    assert!(text.contains("allow and the four figures the phone shows, or deny"), "{text}");
    // What is said when the figures are missing or wrong says how to type them.
    assert!(wording(Shown::WrongFigures).contains("allow 0123"));
    assert!(
        wording(Shown::Shut).contains("Type open") && wording(Shown::Reopened).contains("again")
    );
}

// Row C1: each stage is said with the phone's address, and differently.
// BREAK: two stages are given the same words.
#[test]
fn each_stage_has_its_own_words() {
    let endings = [
        Ending::Denied,
        Ending::NoAnswer,
        Ending::StoppedOnComputer,
        Ending::DesktopDeclined,
        Ending::DesktopEnded,
        Ending::PhoneLeft,
        Ending::BadMessage,
        Ending::Quit,
    ];
    let mut stages = vec![Stage::Approved, Stage::LetIn, Stage::Live];
    stages.extend(endings.map(Stage::Ended));
    let mut said: Vec<String> =
        stages.iter().map(|&stage| wording(Shown::Stage { peer: peer(), stage })).collect();
    assert!(said.iter().all(|text| text.starts_with("192.168.20.198: ")));
    assert!(said[2].contains("LIVE") && said[2].contains("stop"));
    // Open mode's own words: nothing is left to answer, and nothing to
    // allow or deny.
    assert!(said[1].contains("passphrase") && !said[1].contains("answer"), "{}", said[1]);
    assert_eq!(wording(Shown::OpenWords), "Words: stop, open, quit.");
    said.sort();
    said.dedup();
    assert_eq!(said.len(), 11);
}

// Row B2: typed lines reach the desk as words, in order. Law L3: when the
// typing ends, the last word is quit.
// BREAK: lines are not read past the first, or the end of typing is silent.
#[test]
fn typed_lines_arrive_as_words_and_the_end_of_typing_is_quit() {
    let (send, receive) = mpsc::channel();
    let typed = Cursor::new("allow\nnonsense\nstop\n");
    read_words(typed, move |word| send.send(word).is_ok()).join().unwrap();
    let words: Vec<Word> = receive.iter().collect();
    assert_eq!(words, [Word::Allow(None), Word::Unknown, Word::Stop, Word::Quit]);
}

// Rows G1, G2: the folder holds the certificate, its key and the record,
// and nothing else; the key is closed to everyone but the user.
// BREAK: the key is left readable by others, or another file is left behind.
#[test]
fn the_own_folder_holds_three_files_and_a_private_key() {
    let dir = scratch("three");
    let folder = OwnFolder::at(dir.clone()).unwrap();
    folder.certificate(Ipv4Addr::new(192, 168, 20, 180)).unwrap();
    folder.record(&Line::Stopping).unwrap();
    assert_eq!(names_in(&dir), ["certificate.pem", "key.pem", "record.log"]);
    let mode = |name: &str| fs::metadata(dir.join(name)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode("key.pem"), 0o600);
    assert_eq!(mode("record.log"), 0o600);
    assert_eq!(fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
    fs::remove_dir_all(dir).unwrap();
}

// A making that fails leaves nothing half made behind, and a good pair
// already there is left alone when the command that would check it does
// not work: throwing it away would bring the phone a warning for a new
// certificate. Files left by a making that was cut short are cleared.
// BREAK: a failed making leaves a key under another name in the folder,
// or a command that cannot check a certificate gets it made again.
#[test]
fn a_making_that_fails_leaves_nothing_and_spoils_nothing() {
    let dir = scratch("failing");
    let folder = OwnFolder::at(dir.clone()).unwrap();
    let addr = Ipv4Addr::new(192, 168, 20, 180);
    // `false` stands in for an openssl that runs and fails.
    assert!(folder.certificate_made_by(addr, "false").is_err());
    assert_eq!(names_in(&dir), [] as [&str; 0]);
    assert!(folder.certificate_made_by(addr, "/no/such/command").is_err());
    assert_eq!(names_in(&dir), [] as [&str; 0]);
    let good = folder.certificate(addr).unwrap();
    for broken in ["false", "/no/such/command"] {
        let Err(why) = folder.certificate_made_by(addr, broken) else { panic!("{broken}") };
        let why = why.to_string();
        assert!(why.contains("openssl"), "{why}");
    }
    fs::write(dir.join("key.new"), "left by a making cut short").unwrap();
    fs::write(dir.join("certificate.new"), "the same").unwrap();
    let still = folder.certificate(addr).unwrap();
    assert_eq!((still.certificate, still.key), (good.certificate, good.key));
    assert_eq!(names_in(&dir), ["certificate.pem", "key.pem"]);
    fs::remove_dir_all(dir).unwrap();
}

// "Certificate": made once, and made again only when the address changes.
// BREAK: a certificate for another address is reused.
#[test]
fn the_certificate_is_kept_until_the_address_changes() {
    let dir = scratch("cert");
    let folder = OwnFolder::at(dir.clone()).unwrap();
    let first = folder.certificate(Ipv4Addr::new(192, 168, 20, 180)).unwrap();
    let same = folder.certificate(Ipv4Addr::new(192, 168, 20, 180)).unwrap();
    let moved = folder.certificate(Ipv4Addr::new(192, 168, 1, 9)).unwrap();
    assert!(first.certificate.starts_with(b"-----BEGIN CERTIFICATE-----"));
    assert!(first.key.starts_with(b"-----BEGIN PRIVATE KEY-----"));
    assert!(first.certificate == same.certificate, "a good certificate was made again");
    assert!(first.key == same.key, "a good key was made again");
    assert!(first.certificate != moved.certificate, "the old certificate was reused");
    assert!(first.key != moved.key, "the old key was reused");
    // 192.168.20.18 is the start of 192.168.20.180 but is another address.
    let folder = OwnFolder::at(scratch("cert-prefix")).unwrap();
    let long = folder.certificate(Ipv4Addr::new(192, 168, 20, 180)).unwrap();
    let short = folder.certificate(Ipv4Addr::new(192, 168, 20, 18)).unwrap();
    assert!(long.certificate != short.certificate, "an address that only starts alike matched");
    fs::remove_dir_all(folder.path()).unwrap();
    fs::remove_dir_all(dir).unwrap();
}

// Row G3: one line per event, with its time in front, added to the end.
// BREAK: a new line replaces the record instead of being added to it.
#[test]
fn record_lines_are_added_with_their_time() {
    let dir = scratch("record");
    let folder = OwnFolder::at(dir.clone()).unwrap();
    folder.record(&Line::Asked { peer: peer() }).unwrap();
    folder.record(&Line::Allowed { peer: peer(), by_phrase: false }).unwrap();
    let text = fs::read_to_string(dir.join("record.log")).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].ends_with("Z ASKED 192.168.20.198"), "{}", lines[0]);
    assert!(lines[1].ends_with("Z ALLOWED 192.168.20.198"), "{}", lines[1]);
    assert!(
        lines[0].starts_with("20")
            && lines[0].len() == "2026-12-12 01:38:07Z ASKED 192.168.20.198".len()
    );
    fs::remove_dir_all(dir).unwrap();
}

// Row G2: a key that others can read is not used.
// BREAK: a key readable by others is accepted.
#[test]
fn a_key_others_can_read_is_refused() {
    let dir = scratch("open-key");
    let folder = OwnFolder::at(dir.clone()).unwrap();
    let addr = Ipv4Addr::new(192, 168, 20, 180);
    folder.certificate(addr).unwrap();
    fs::set_permissions(dir.join("key.pem"), fs::Permissions::from_mode(0o644)).unwrap();
    let refused = folder.certificate(addr).err().expect("the open key was accepted");
    assert!(refused.to_string().contains("can be read by others"), "{refused}");
    fs::remove_dir_all(dir).unwrap();
}

// "Certificate": if making the key once failed half way and left it empty,
// the next run makes both again rather than tripping over it for ever.
// BREAK: an empty key is taken for a good one.
#[test]
fn a_half_made_key_is_made_again() {
    let dir = scratch("half-key");
    let folder = OwnFolder::at(dir.clone()).unwrap();
    let addr = Ipv4Addr::new(192, 168, 20, 180);
    let first = folder.certificate(addr).unwrap();
    fs::write(dir.join("key.pem"), b"").unwrap();
    let second = folder.certificate(addr).unwrap();
    assert!(second.key.starts_with(b"-----BEGIN PRIVATE KEY-----"));
    assert!(second.certificate != first.certificate, "the certificate of the lost key was kept");
    fs::remove_dir_all(dir).unwrap();
}

/// The squares of a drawn code, dark or not, without its border.
fn squares(lines: &[String]) -> Vec<Vec<bool>> {
    let mut rows = Vec::new();
    for line in lines {
        let drawn = line.trim_start_matches("\x1b[30;107m").trim_end_matches("\x1b[0m");
        let halves = |upper: bool| {
            let dark = move |square| match square {
                '\u{2588}' => true,
                '\u{2580}' => upper,
                '\u{2584}' => !upper,
                _ => false,
            };
            drawn.chars().map(dark).collect::<Vec<bool>>()
        };
        rows.extend([halves(true), halves(false)]);
    }
    let size = rows[0].len() - 8;
    rows[4..4 + size].iter().map(|row| row[4..4 + size].to_vec()).collect()
}

// Design 06, row Q1: the address is drawn as a QR code. An address fits
// the code 25 squares each way; three of its corners hold the marks a
// camera finds it by, and the fourth does not; another address is
// another code; and a short address gives the squares a reader has read.
// BREAK: what is drawn is not a QR code of the address.
#[test]
fn an_address_is_drawn_as_a_code() {
    use sss_shell_console::code::code_of;
    let lines = code_of("https://192.168.1.20:8443").unwrap();
    assert_eq!((lines.len(), lines[0].chars().count()), (17, 33 + 13));
    let code = squares(&lines);
    assert_eq!(code.len(), 25);
    let mark = |left: usize, top: usize| {
        (0..7).all(|y| {
            (0..7).all(|x| {
                let ring = x == 0 || y == 0 || x == 6 || y == 6;
                let eye = (2..5).contains(&x) && (2..5).contains(&y);
                code[top + y][left + x] == (ring || eye)
            })
        })
    };
    assert_eq!([mark(0, 0), mark(18, 0), mark(0, 18), mark(18, 18)], [true, true, true, false]);
    assert_ne!(code_of("https://192.168.1.21:8443").unwrap(), lines);
    // The squares themselves, for a short address: this very drawing was
    // read back as "https://a" by a QR reader when the test was written.
    let known = [
        "                             ",
        "                             ",
        "    █▀▀▀▀▀█ ▀▀█▄▀ █▀▀▀▀▀█    ",
        "    █ ███ █ █ ▀█▀ █ ███ █    ",
        "    █ ▀▀▀ █ ▄ ██  █ ▀▀▀ █    ",
        "    ▀▀▀▀▀▀▀ █▄█▄█ ▀▀▀▀▀▀▀    ",
        "     ▀▄▀▄█▀▀██▄▄▀▀██▄▀▀ █    ",
        "     ▀▄▄█▀▀▀▀█▀▀▀ ▄ ▄▄▀▄█    ",
        "     ▀ ▀  ▀▀▄▀  ▀  █ ▀  ▄    ",
        "    █▀▀▀▀▀█ █▄█▀▄█ ▄█▀▀▀     ",
        "    █ ███ █ ▄ ▀█▀▀▀ █▀ █▄    ",
        "    █ ▀▀▀ █ ▄▀▄ ▀▄▄ ▀ ▀ ▀    ",
        "    ▀▀▀▀▀▀▀  ▀▀▀▀   ▀  ▀     ",
        "                             ",
        "                             ",
    ];
    let drawn = code_of("https://a").unwrap();
    let inner = |line: &String| line[9..line.len() - 4].to_owned();
    assert_eq!(drawn.iter().map(inner).collect::<Vec<_>>(), known);
    let with_words = code_of("https://192.168.1.20:8443/a-b-c-d-e-f").unwrap();
    assert!(with_words.len() > lines.len());
}
