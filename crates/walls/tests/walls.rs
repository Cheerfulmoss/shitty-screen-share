//! Design 00, rows W1 to W10: the walls between the parts. These tests walk
//! the real source and manifests. They carry no lists of excused names:
//! what a rule allows is decided by where a file is, never by what it is
//! called.

use std::path::Path;

use sss_walls::{
    SHIPPED, code_only, files_under, functions, manifest_section, name_of, read, root, source_of,
};

fn manifest(part: &str) -> String {
    read(&root().join("crates").join(part).join("Cargo.toml"))
}

/// Every place in a part's shipped code that names one of `needles`,
/// leaving out files for which `allowed` says yes.
fn naming(part: &str, needles: &[&str], allowed: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    for file in source_of(part).into_iter().filter(|f| !allowed(f)) {
        let code = code_only(&read(&file));
        for (number, line) in code.lines().enumerate() {
            for needle in needles.iter().filter(|n| line.contains(**n)) {
                found.push(format!("{}:{} names {needle}", name_of(&file), number + 1));
            }
        }
    }
    found
}

const FILE_SYSTEM: [&str; 5] = ["std::fs", "fs::", "OpenOptions", "File::", "std::path"];
const OUTGOING: [&str; 5] =
    ["TcpStream::connect", "UdpSocket", ".connect(", "ToSocketAddrs", "connect_timeout"];
const SOCKETS: [&str; 3] = ["TcpStream", "TcpListener", "UdpSocket"];
const OWN_CLOCK: [&str; 3] = ["SystemTime", "Instant", "std::thread"];
const OUTSIDE_WORLD: [&str; 2] = ["std::process", "std::env"];

// Row W1.
// BREAK: the core takes on a library, a socket, a file or a clock.
#[test]
fn w1_the_core_depends_on_nothing_and_touches_nothing() {
    assert_eq!(manifest_section(&manifest("core"), "dependencies"), Vec::<String>::new());
    let needles = [&FILE_SYSTEM[..], &SOCKETS[..], &OWN_CLOCK[..], &OUTSIDE_WORLD[..]].concat();
    assert_eq!(naming("core", &needles, |_| false), Vec::<String>::new());
}

// Row W2.
// BREAK: one shell starts to depend on another.
#[test]
fn w2_no_shell_depends_on_another() {
    for part in SHIPPED.iter().filter(|p| **p != "core" && **p != "app") {
        let mut needs = manifest_section(&manifest(part), "dependencies");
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

// Row W4 (law L1, row A5).
// BREAK: some shipped code opens an outgoing connection.
#[test]
fn w4_nothing_shipped_opens_an_outgoing_connection() {
    for part in SHIPPED {
        assert_eq!(naming(part, &OUTGOING, |_| false), Vec::<String>::new());
        let depends = manifest_section(&manifest(part), "dependencies");
        assert!(!depends.contains(&"sss-test-phone".to_owned()), "{part} ships the test phone");
    }
}

// Row W5.
// BREAK: a library is used without a row in DEPENDENCIES.md, or a row is unused.
#[test]
fn w5_every_library_has_its_row() {
    let mut used: Vec<String> = SHIPPED
        .iter()
        .flat_map(|part| manifest_section(&manifest(part), "dependencies"))
        .filter(|name| !name.starts_with("sss-"))
        .collect();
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
// BREAK: the test-peers feature is turned on by default or by a shipped part.
#[test]
fn w8_test_peers_is_never_on_by_default() {
    for part in SHIPPED {
        let text = manifest(part);
        let features = manifest_section(&text, "features");
        assert!(!features.contains(&"default".to_owned()), "{part} has default features");
        for line in text.lines().filter(|l| l.contains("test-peers") && !l.trim().starts_with('#'))
        {
            let own_feature = line.starts_with("test-peers = [");
            let in_dev =
                text.split_once("[dev-dependencies]").is_some_and(|(_, dev)| dev.contains(line));
            assert!(own_feature || in_dev, "{part}: {line}");
        }
    }
    for file in [".github/workflows/build.yml", "README.md", "x"] {
        assert!(!read(&root().join(file)).contains("test-peers"), "{file} mentions test-peers");
    }
}

// Row W9 (law L2): only the desk can make what reaches the phone's
// channel or the pointer.
// BREAK: some other module makes an outgoing message or a passed input.
#[test]
fn w9_only_the_desk_mints_messages_and_inputs() {
    let minting = ["Outgoing::status(", "Outgoing::picture(", "Outgoing {", "PassedInput {"];
    let desk = [root().join("crates/core/src/desk.rs"), root().join("crates/core/src/outgoing.rs")];
    for part in SHIPPED {
        let found = naming(part, &minting, |file| desk.iter().any(|d| d == file));
        assert_eq!(found, Vec::<String>::new());
    }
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
