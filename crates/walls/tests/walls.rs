//! Design 00, the rows that are kept (R16): every library has its row, the
//! size limits hold, nothing is left over, and the build for tests is never
//! the default. The compiler holds the rest: the core's manifest names no
//! library, and `unsafe` is forbidden for the whole workspace.

use std::process::Command;

use sss_walls::{
    SHIPPED, code_only, depends_on, files_under, functions, manifest_section, name_of, read, root,
};

fn manifest(part: &str) -> String {
    read(&root().join("crates").join(part).join("Cargo.toml"))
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
