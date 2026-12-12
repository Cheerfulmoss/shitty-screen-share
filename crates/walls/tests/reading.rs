//! The wall tests read Rust source themselves. These tests hold that
//! reading to account: ordinary Rust must not make it miss code, take a
//! comment for code, or lose a function.

use sss_walls::{code_only, depends_on, functions};

fn kept(source: &str) -> String {
    code_only(source).split_whitespace().collect::<Vec<_>>().join(" ")
}

// BREAK: comments or strings are left in as if they were code.
#[test]
fn comments_and_strings_are_blanked_and_code_is_kept() {
    assert_eq!(kept("let a = 1; // std::fs here\nlet b = 2;"), "let a = 1; let b = 2;");
    assert_eq!(kept("let s = \"std::fs \\\" still\"; go();"), "let s = ; go();");
    assert_eq!(kept("let r = r#\"a \" std::fs\"#; go();"), "let r = ; go();");
    assert_eq!(kept("let b = b\"std::fs\"; go();"), "let b = ; go();");
    assert_eq!(code_only("a\n/* x\ny */\nb").lines().count(), 4);
}

// Block comments nest. Code after a nested comment must still be seen, and
// text inside one must not be.
// BREAK: a block comment is taken to end at the first `*/`.
#[test]
fn nested_block_comments_end_where_they_really_end() {
    assert_eq!(kept("/* a /* b */ use std::fs; */ real();"), "real();");
    let hidden = "/* a /* b */ \" */ let seen = std::fs::read(p); let s = \"x\";";
    assert_eq!(kept(hidden), "let seen = std::fs::read(p); let s = ;");
}

// BREAK: an escaped quote in a character ends the character early, or a
// lifetime is taken for a character.
#[test]
fn characters_and_lifetimes_are_told_apart() {
    assert_eq!(kept("m(c, \'\\\'\' | \'{\'); f();"), "m(c, | ); f();");
    assert_eq!(kept("let q = \'\"\'; g();"), "let q = ; g();");
    assert_eq!(kept("let n = \'\\u{7B}\'; g();"), "let n = ; g();");
    assert_eq!(
        kept("fn f<\'a>(x: &\'a str) -> &\'a str { x }"),
        "fn f<\'a>(x: &\'a str) -> &\'a str { x }"
    );
}

fn lines_of(body: usize, signature: &str) -> Vec<(usize, usize)> {
    let middle = "    work();\n".repeat(body);
    functions(&code_only(&format!("{signature} {{\n{middle}}}\n")))
}

// Row W6: a function is measured whatever its signature looks like.
// BREAK: a `;` in the signature, as in `[u8; 4]`, makes the function vanish.
#[test]
fn a_function_is_measured_whatever_its_signature() {
    assert_eq!(lines_of(60, "fn plain(x: u8) -> u8"), [(1, 62)]);
    assert_eq!(lines_of(60, "fn takes(x: [u8; 4]) -> u8"), [(1, 62)]);
    assert_eq!(lines_of(60, "fn gives() -> [u8; 4]"), [(1, 62)]);
    assert_eq!(lines_of(60, "fn bound<T>(x: T) -> u8\nwhere\n    T: Into<[u8; 4]>,"), [(1, 64)]);
}

// A function with no body ends at its `;` and is not measured; the one
// after it is measured on its own, from its own first line.
// BREAK: a function with no body, or `fn` used as a type, is counted.
#[test]
fn what_is_not_a_function_body_is_not_measured() {
    let lines = [
        "trait T {",
        "    fn no_body(&self) -> u8;",
        "    fn with_body(&self) -> u8 {",
        "        1",
        "    }",
        "}",
        "type F = fn(u8) -> u8;",
    ];
    let source = lines.join("\n");
    assert_eq!(functions(&code_only(&source)), [(3, 3)]);
}

// Rows W2, W4, W5: a dependency is seen however the manifest writes it.
// BREAK: a dependency written as a table of its own, or for one kind of
// machine only, is not seen.
#[test]
fn every_form_of_dependency_is_seen() {
    let manifest = [
        "[package]",
        "name = \"x\"",
        "[dependencies]",
        "plain = \"1\"",
        "# not-this = \"1\"",
        "[dependencies.tabled]",
        "path = \"../tabled\"",
        "[target.'cfg(unix)'.dependencies]",
        "for-unix = \"1\"",
        "[build-dependencies]",
        "at-build = \"1\"",
        "[dev-dependencies]",
        "only-for-tests = \"1\"",
        "[features]",
        "extra = []",
    ];
    let seen = depends_on(&manifest.join("\n"));
    assert_eq!(seen, ["plain", "tabled", "for-unix", "at-build"]);
}
