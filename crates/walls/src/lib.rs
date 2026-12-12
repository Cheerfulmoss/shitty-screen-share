//! Helpers for the tests that keep the walls standing (design 00). They
//! read the project's own source and manifests.

use std::fs;
use std::path::{Path, PathBuf};

/// The parts that ship, by folder name under `crates/`.
pub const SHIPPED: [&str; 8] = [
    "core",
    "shell-net",
    "shell-console",
    "shell-jpeg",
    "shell-desktop",
    "practice",
    "app",
    "probe",
];

/// The parts that are programs: they join other parts and may depend on
/// several of them.
pub const PROGRAMS: [&str; 2] = ["app", "probe"];

/// The top of the repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

/// Every file under `dir` whose name ends with `ending`, sorted.
pub fn files_under(dir: &Path, ending: &str) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut waiting = vec![dir.to_path_buf()];
    while let Some(next) = waiting.pop() {
        let Ok(entries) = fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.map(|e| e.unwrap().path()) {
            if entry.is_dir() {
                waiting.push(entry);
            } else if entry.to_string_lossy().ends_with(ending) {
                found.push(entry);
            }
        }
    }
    found.sort();
    found
}

/// The shipped source files of one part: everything under its `src`.
pub fn source_of(part: &str) -> Vec<PathBuf> {
    files_under(&root().join("crates").join(part).join("src"), ".rs")
}

pub fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

pub fn name_of(path: &Path) -> String {
    path.strip_prefix(root()).unwrap().to_string_lossy().into_owned()
}

/// Rust source with every comment, string and character literal blanked
/// out, line breaks kept. What is left is the code that names things.
pub fn code_only(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let mut i = 0;
    while i < chars.len() {
        let rest = &chars[i..];
        let skip = if rest.starts_with(&['/', '/']) {
            rest.iter().position(|&c| c == '\n').unwrap_or(rest.len())
        } else if rest.starts_with(&['/', '*']) {
            block_comment(rest)
        } else if let Some(length) = string_literal(rest) {
            length
        } else if let Some(length) = char_literal(rest) {
            length
        } else {
            out.push(chars[i]);
            i += 1;
            continue;
        };
        out.extend(rest[..skip].iter().map(|&c| if c == '\n' { '\n' } else { ' ' }));
        i += skip;
    }
    out
}

/// The length of the block comment at the start of `rest`. Block comments
/// nest in Rust, so the end is where the nesting comes back to nothing.
fn block_comment(rest: &[char]) -> usize {
    let (mut depth, mut i) = (0usize, 0usize);
    while i + 1 < rest.len() {
        match (rest[i], rest[i + 1]) {
            ('/', '*') => (depth, i) = (depth + 1, i + 2),
            ('*', '/') if depth == 1 => return i + 2,
            ('*', '/') => (depth, i) = (depth - 1, i + 2),
            _ => i += 1,
        }
    }
    rest.len()
}

/// The length of a string literal at the start of `rest`, raw or not.
fn string_literal(rest: &[char]) -> Option<usize> {
    let after_b = usize::from(rest.first() == Some(&'b'));
    if rest.get(after_b) == Some(&'r') {
        let hashes = rest[after_b + 1..].iter().take_while(|&&c| c == '#').count();
        let open = after_b + 1 + hashes;
        if rest.get(open) != Some(&'"') {
            return None;
        }
        let mut closing = vec!['"'];
        closing.extend(std::iter::repeat_n('#', hashes));
        let body = &rest[open + 1..];
        let end = body.windows(closing.len()).position(|w| w == closing.as_slice());
        return Some(end.map_or(rest.len(), |at| open + 1 + at + closing.len()));
    }
    if rest.get(after_b) != Some(&'"') {
        return None;
    }
    let mut i = after_b + 1;
    while i < rest.len() && rest[i] != '"' {
        i += if rest[i] == '\\' { 2 } else { 1 };
    }
    Some((i + 1).min(rest.len()))
}

/// The length of a character literal at the start of `rest`. A lifetime
/// such as `'a` is not one.
fn char_literal(rest: &[char]) -> Option<usize> {
    match rest {
        // The character after the backslash is part of the escape, even
        // when it is itself a quote; the literal ends at the next quote.
        ['\'', '\\', _, after @ ..] => {
            let end = after.iter().position(|&c| c == '\'')?;
            Some(end + 4)
        }
        ['\'', _, '\'', ..] => Some(3),
        _ => None,
    }
}

/// The names under one `[section]` of a manifest, as `name = ...` lines.
pub fn manifest_section(manifest: &str, section: &str) -> Vec<String> {
    let mut inside = false;
    let mut names = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            inside = line == format!("[{section}]");
        } else if inside
            && !line.starts_with('#')
            && let Some((name, _)) = line.split_once('=')
        {
            names.push(name.trim().to_owned());
        }
    }
    names
}

/// Everything a manifest makes its package depend on when it ships: in
/// whatever form the manifest writes it (`[dependencies]`, a table of its
/// own such as `[dependencies.name]`, per-target tables, build
/// dependencies). Dependencies for tests only are left out.
pub fn depends_on(manifest: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut listing = false;
    for line in manifest.lines().map(str::trim) {
        if let Some(header) = line.strip_prefix('[') {
            let header = header.trim_end_matches(']').trim_matches('[');
            let parts: Vec<&str> = header.split('.').collect();
            let kind = |part: &&str| *part == "dependencies" || *part == "build-dependencies";
            listing = parts.last().is_some_and(kind);
            // `[dependencies.name]`: the table itself is one dependency.
            if parts.len() >= 2 && kind(&parts[parts.len() - 2]) {
                names.push(parts[parts.len() - 1].to_owned());
            }
        } else if listing
            && !line.starts_with('#')
            && let Some((name, _)) = line.split_once('=')
        {
            names.push(name.trim().to_owned());
        }
    }
    names
}

/// Each function in `code` (already through `code_only`): the line it
/// starts on, counted from 1, and how many lines it runs to.
pub fn functions(code: &str) -> Vec<(usize, usize)> {
    let lines: Vec<&str> = code.lines().collect();
    let mut found = Vec::new();
    for (start, line) in lines.iter().enumerate() {
        let words = format!(" {} ", line.trim());
        if !words.contains(" fn ") {
            continue;
        }
        let mut depth = 0i32;
        let mut opened = false;
        // How deep inside ( ) and [ ] the signature is: a `;` in there,
        // as in `[u8; 4]`, does not end a function that has no body.
        let mut inside = 0i32;
        for (offset, body_line) in lines[start..].iter().enumerate() {
            for c in body_line.chars() {
                match c {
                    '(' | '[' => inside += 1,
                    ')' | ']' => inside -= 1,
                    '{' => (depth, opened) = (depth + 1, true),
                    '}' => depth -= 1,
                    ';' if !opened && inside == 0 => depth = -1,
                    _ => {}
                }
            }
            if depth < 0 {
                break;
            }
            if opened && depth == 0 {
                found.push((start + 1, offset + 1));
                break;
            }
        }
    }
    found
}
