//! Design 00, rows W1 to W10: the walls between the parts. These tests walk
//! the real source and manifests. They carry no lists of excused names:
//! what a rule allows is decided by where a file is, never by what it is
//! called.

use std::path::Path;
use std::process::Command;

use sss_walls::{
    PROGRAMS, SHIPPED, code_only, depends_on, files_under, functions, manifest_section, name_of,
    read, root, source_of,
};

fn manifest(part: &str) -> String {
    read(&root().join("crates").join(part).join("Cargo.toml"))
}

/// Every place in a part's shipped code that uses one of `names` as a
/// word of its own, leaving out files for which `allowed` says yes. Going
/// by whole words catches a name however it is brought in: spelled out,
/// in a grouped `use`, or renamed.
fn naming(part: &str, names: &[&str], allowed: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for file in source_of(part).into_iter().filter(|f| !allowed(f)) {
        let code = code_only(&read(&file));
        for (number, line) in code.lines().enumerate() {
            let words = line.split(|c: char| !c.is_alphanumeric() && c != '_');
            for word in words.filter(|word| names.contains(word)) {
                found.push(format!("{}:{} names {word}", name_of(&file), number + 1));
            }
        }
    }
    found
}

/// Every place in a part's shipped code that holds one of `texts`.
fn holding(part: &str, texts: &[&str], allowed: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for file in source_of(part).into_iter().filter(|f| !allowed(f)) {
        let code = code_only(&read(&file));
        for (number, line) in code.lines().enumerate() {
            for text in texts.iter().filter(|text| line.contains(**text)) {
                found.push(format!("{}:{} holds {text}", name_of(&file), number + 1));
            }
        }
    }
    found
}

const FILE_SYSTEM: [&str; 8] =
    ["fs", "File", "OpenOptions", "DirBuilder", "Path", "PathBuf", "read_dir", "read_to_string"];
const OUTGOING: [&str; 2] = ["connect", "connect_timeout"];
// Every name by which a network socket, or a way to one, can be reached.
const SOCKETS: [&str; 8] = [
    "TcpStream",
    "TcpListener",
    "UdpSocket",
    "Incoming",
    "IntoIncoming",
    "SocketAddr",
    "ToSocketAddrs",
    "zbus",
];
const OWN_CLOCK: [&str; 4] = ["SystemTime", "Instant", "thread", "sleep"];
const OUTSIDE_WORLD: [&str; 3] = ["process", "env", "Command"];

// Row W1.
// BREAK: the core takes on a library, a socket, a file or a clock.
#[test]
fn w1_the_core_depends_on_nothing_and_touches_nothing() {
    assert_eq!(depends_on(&manifest("core")), Vec::<String>::new());
    let needles = [&FILE_SYSTEM[..], &SOCKETS[..], &OWN_CLOCK[..], &OUTSIDE_WORLD[..]].concat();
    assert_eq!(naming("core", &needles, |_| false), Vec::<String>::new());
}

// Row W2.
// BREAK: one shell starts to depend on another.
#[test]
fn w2_no_shell_depends_on_another() {
    for part in SHIPPED.iter().filter(|p| **p != "core" && !PROGRAMS.contains(p)) {
        let mut needs = depends_on(&manifest(part));
        needs.retain(|name| name.starts_with("sss-"));
        assert_eq!(needs, ["sss-core"], "{part} must depend on the core and no other part");
    }
}

// Row W3 (law L4).
// BREAK: a part other than the console's file module touches the file system.
#[test]
fn w3_only_the_file_module_touches_files() {
    let file_module = root().join("crates/shell-console/src/files.rs");
    for part in SHIPPED {
        let found = naming(part, &FILE_SYSTEM, |file| file == file_module);
        assert_eq!(found, Vec::<String>::new());
    }
    assert!(!naming("shell-console", &FILE_SYSTEM, |_| false).is_empty());
}

// Row W4 (law L1, row A5). Network sockets are named in the door and
// nowhere else, and the door hands none of them out under another name.
// Nothing "connects" anywhere, with one exception found by its place: the
// KDE part's frames file connects a stream of frames to the desktop, which
// is not a network connection and names no socket. The message bus is
// reached only through the portal library, never by name: it can dial out.
// BREAK: some shipped code opens an outgoing connection.
#[test]
fn w4_nothing_shipped_opens_an_outgoing_connection() {
    let door = root().join("crates/shell-net/src");
    let frames = root().join("crates/shell-desktop/src/frames.rs");
    for part in SHIPPED {
        let outside_door = naming(part, &SOCKETS, |file| file.starts_with(&door));
        assert_eq!(outside_door, Vec::<String>::new());
        assert_eq!(naming(part, &OUTGOING, |file| file == frames), Vec::<String>::new());
        assert_eq!(
            naming(part, &["UdpSocket", "ToSocketAddrs", "zbus"], |_| false),
            Vec::<String>::new()
        );
        let depends = depends_on(&manifest(part));
        assert!(!depends.contains(&"sss-test-phone".to_owned()), "{part} ships the test phone");
    }
    for file in files_under(&door, ".rs") {
        for line in code_only(&read(&file)).lines().map(str::trim) {
            let hands_out = line.starts_with("pub type") || line.starts_with("pub use");
            let a_socket = SOCKETS.iter().any(|name| line.contains(name));
            assert!(!(hands_out && a_socket), "{}: {line}", name_of(&file));
        }
    }
}

// Row W5.
// BREAK: a library is used without a row in DEPENDENCIES.md, or a row is unused.
#[test]
fn w5_every_library_has_its_row() {
    let all: Vec<String> = SHIPPED.iter().flat_map(|part| depends_on(&manifest(part))).collect();
    // A dependency that is one of this project's own parts needs no row;
    // one that only has a name like theirs does.
    let own = own_parts();
    let mut used: Vec<String> =
        all.into_iter().filter(|name| !own.iter().any(|(_, part)| part == name)).collect();
    used.sort();
    used.dedup();
    let document = read(&root().join("docs/DEPENDENCIES.md"));
    let in_use = document.split_once("## In use").expect("no In use section").1;
    let mut rows: Vec<String> = in_use
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once('`'))
        .map(|(name, _)| name.to_owned())
        .collect();
    rows.sort();
    assert_eq!(used, rows);
}

// Row W6: the size limits in RULES.md.
// BREAK: a line, a file or a function grows past its limit.
#[test]
fn w6_the_size_limits_hold() {
    let mut over = Vec::new();
    for file in files_under(&root().join("crates"), ".rs") {
        let (name, text) = (name_of(&file), read(&file));
        let is_test = name.contains("/tests/");
        let longest_file = if is_test { 500 } else { 300 };
        if text.lines().count() > longest_file {
            over.push(format!("{name} has {} lines", text.lines().count()));
        }
        for (number, line) in text.lines().enumerate() {
            if line.chars().count() > 100 {
                over.push(format!("{name}:{} is {} characters", number + 1, line.chars().count()));
            }
        }
        for (start, length) in functions(&code_only(&text)) {
            if length > 40 && !is_test {
                over.push(format!("{name}:{start} is a function of {length} lines"));
            }
        }
    }
    // The page's script and its tests: the same limits on a file and a line.
    for file in files_under(&root().join("crates"), ".js") {
        let (name, text) = (name_of(&file), read(&file));
        let longest_file = if name.contains("/tests/") { 500 } else { 300 };
        if text.lines().count() > longest_file {
            over.push(format!("{name} has {} lines", text.lines().count()));
        }
        for (number, line) in text.lines().enumerate() {
            if line.chars().count() > 100 {
                over.push(format!("{name}:{} is {} characters", number + 1, line.chars().count()));
            }
        }
    }
    assert_eq!(over, Vec::<String>::new());
}

// Row W7.
// BREAK: a temporary tag or commented-out code is left in.
#[test]
fn w7_no_leftovers() {
    let tags = [format!("[{}]", "DEBUG"), format!("[{}]", "WIP")];
    let mut left = Vec::new();
    for file in files_under(&root().join("crates"), ".rs") {
        for (number, line) in read(&file).lines().enumerate() {
            let at = format!("{}:{}", name_of(&file), number + 1);
            if tags.iter().any(|tag| line.contains(tag.as_str())) {
                left.push(format!("{at} has a temporary tag"));
            }
            let comment = line.trim().strip_prefix("// ").unwrap_or("");
            let starts = ["let ", "use ", "fn ", "pub ", "return ", "if ", "for "];
            let like_code = comment.ends_with(");")
                || comment.ends_with(" {")
                || comment == "}"
                || (comment.ends_with(';') && starts.iter().any(|w| comment.starts_with(w)));
            if like_code {
                left.push(format!("{at} looks like commented-out code"));
            }
        }
    }
    assert_eq!(left, Vec::<String>::new());
}

// Row W8 (law L1): the switch that lets this computer count as a home
// network is off unless a test, or someone building by hand, turns it on.
// A manifest may name it in two places only: where a part defines its own
// switch of that name, and under its test-only dependencies.
// BREAK: the test-peers feature is turned on by default or by a shipped part.
#[test]
fn w8_test_peers_is_never_on_by_default() {
    for part in SHIPPED {
        let text = manifest(part);
        assert!(!manifest_section(&text, "features").contains(&"default".to_owned()), "{part}");
        let mut section = "";
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                section = line;
            } else if line.contains("test-peers") && !line.starts_with('#') {
                let own_switch = section == "[features]" && line.starts_with("test-peers = [");
                let for_tests = section == "[dev-dependencies]";
                assert!(own_switch || for_tests, "{part}, under {section}: {line}");
            }
        }
    }
    for file in [".github/workflows/build.yml", "README.md", "x"] {
        let text = read(&root().join(file));
        // The last three are other ways to hand the compiler a switch.
        for banned in ["test-peers", "--all-features", "RUSTFLAGS", "--cfg", "--config"] {
            assert!(!text.contains(banned), "{file} has {banned}");
        }
        for (at, word) in text.match_indices("--features") {
            let after = text[at + word.len()..].strip_prefix(" kde");
            let only_kde =
                after.is_some_and(|rest| !rest.starts_with(|c: char| !c.is_whitespace()));
            assert!(only_kde, "{file} turns on a feature other than kde");
        }
    }
    assert!(!root().join(".cargo").exists(), "a .cargo folder can set switches for every build");
    // The text can be spelled around; what cargo itself turns on cannot.
    let kde = &["--features", "kde"][..];
    let shipped =
        [("shitty-screen-share", &[][..]), ("shitty-screen-share", kde), ("sss-probe", kde)];
    for (program, with) in shipped {
        let asked = Command::new(env!("CARGO"))
            .args(["tree", "-e", "no-dev,features", "-i", "sss-core", "-p", program])
            .args(with)
            .current_dir(root())
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&asked.stdout);
        assert!(asked.status.success() && said.contains("sss-core"), "cargo tree failed: {said}");
        assert!(!said.contains("test-peers"), "{program} ships with test-peers on:\n{said}");
    }
}

// Row W9 (law L2): only the desk can make what reaches the phone's
// channel or the pointer. The makers are closed to other crates, and
// inside the core only the desk calls them.
// BREAK: some other module makes an outgoing message or a passed input,
// or a maker is opened to other crates.
#[test]
fn w9_only_the_desk_mints_messages_and_inputs() {
    let desk = root().join("crates/core/src/desk.rs");
    let outgoing = root().join("crates/core/src/outgoing.rs");
    let calls = ["Outgoing::status(", "Outgoing::picture(", "PassedInput {"];
    for part in SHIPPED {
        assert_eq!(holding(part, &calls, |file| file == desk), Vec::<String>::new());
        assert_eq!(holding(part, &["Outgoing {"], |file| file == outgoing), Vec::<String>::new());
    }
    let makers = code_only(&read(&outgoing));
    assert!(makers.contains("pub(crate) fn status(") && makers.contains("pub(crate) fn picture("));
    let open = ["pub fn status(", "pub fn picture(", "pub bytes", "pub event", "pub session"];
    assert_eq!(
        holding("core", &open, |file| file != desk && file != outgoing),
        Vec::<String>::new()
    );
    assert_eq!(holding("core", &open, |file| file == desk || file == outgoing).len(), 0);
}

// Row W13: open mode has one way in and the passphrase one way out. The
// passphrase is made in the program's entry and nowhere else; its words
// are given out where the console is greeted and nowhere else; a desk for
// open mode is made in the program's loop and nowhere else.
// BREAK: the passphrase is printed, recorded or sent from somewhere else,
// or open mode is switched on from a second place.
#[test]
fn w13_open_mode_has_one_way_in_and_the_passphrase_one_way_out() {
    let app = root().join("crates/app/src/lib.rs");
    let greeting = root().join("crates/app/src/start.rs");
    let entry = root().join("crates/app/src/main.rs");
    let phrase = root().join("crates/core/src/phrase.rs");
    for part in SHIPPED {
        let none = Vec::<String>::new();
        assert_eq!(holding(part, &[".words()", "Phrase::words"], |file| file == greeting), none);
        assert_eq!(holding(part, &["Desk::for_open_mode("], |file| file == app), none);
        assert_eq!(holding(part, &["Phrase::from_numbers("], |file| file == entry), none);
        assert_eq!(holding(part, &["Phrase("], |file| file == phrase), none);
    }
    let said = code_only(&read(&greeting)).matches(".words()").count();
    assert_eq!(said, 1, "the passphrase's words are given out more than once");
}

// Row W10: no part may use `unsafe`.
// BREAK: a part opts out of the workspace's lints.
#[test]
fn w10_unsafe_code_is_forbidden_everywhere() {
    assert!(read(&root().join("Cargo.toml")).contains("unsafe_code = \"forbid\""));
    for manifest in files_under(&root().join("crates"), "Cargo.toml") {
        let text = read(&manifest);
        assert!(text.contains("[lints]\nworkspace = true"), "{}", name_of(&manifest));
    }
}

// Row W11 (laws L1, L4, L5): another program can do anything this one may
// not. Only the console's two files that run `openssl` and `ip` may start
// one, found by their place.
// BREAK: some other shipped code runs a program.
#[test]
fn w11_only_the_console_runs_other_programs() {
    let console = root().join("crates/shell-console/src");
    let may = [console.join("files.rs"), console.join("networks.rs")];
    for part in SHIPPED {
        let found =
            naming(part, &["Command", "Stdio", "Child"], |file| may.iter().any(|m| m == file));
        assert_eq!(found, Vec::<String>::new());
    }
    assert!(!naming("shell-console", &["Command"], |_| false).is_empty());
}

// Row W12: every wall reads a part's own `src`. So a part's code must all
// be there: nothing pulled in from another place, and nothing run at
// build time.
// BREAK: a shipped part takes code from outside its own source folder.
#[test]
fn w12_a_parts_code_is_all_in_its_own_source() {
    let pulls_in = ["#[path", "include!(", "include_bytes!("];
    for part in SHIPPED {
        assert_eq!(holding(part, &pulls_in, |_| false), Vec::<String>::new());
        let dir = root().join("crates").join(part);
        assert!(!dir.join("build.rs").exists(), "{part} has a build script");
        let text = manifest(part);
        for line in text.lines().map(str::trim) {
            let elsewhere = line.starts_with("[lib]") || line.starts_with("[[bin]]");
            assert!(!elsewhere && !line.starts_with("build ="), "{part}: {line}");
        }
        // A part may be built from another of this project's parts, and
        // from no other folder. No escapes, so that the word cannot be
        // spelled around.
        assert!(!text.contains('\\'), "{part}: a manifest with an escape in it");
        let own = own_parts();
        for (at, word) in text.match_indices("path") {
            let after = text[at + word.len()..].strip_prefix(" = \"../");
            let folder = after.and_then(|rest| rest.split_once('"')).map(|(folder, _)| folder);
            let known = folder.is_some_and(|folder| own.iter().any(|(dir, _)| dir == folder));
            assert!(known, "{part}: a path that is not one of this project's parts");
        }
    }
    // Nor may the project's own manifest swap a library for another.
    let whole = read(&root().join("Cargo.toml"));
    for banned in ["patch", "replace", "path", "\\"] {
        assert!(!whole.contains(banned), "the project's manifest has {banned}");
    }
}

/// This project's parts: each one's folder under `crates` and its name.
fn own_parts() -> Vec<(String, String)> {
    let crates = root().join("crates");
    let mut parts = Vec::new();
    for entry in std::fs::read_dir(&crates).unwrap() {
        let folder = entry.unwrap().file_name().to_string_lossy().into_owned();
        let text = read(&crates.join(&folder).join("Cargo.toml"));
        let name = text.lines().find_map(|line| line.strip_prefix("name = \""));
        let name = name.and_then(|rest| rest.strip_suffix('"')).expect("a part without a name");
        parts.push((folder, name.to_owned()));
    }
    parts
}
