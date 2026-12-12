//! The command line: what it does not understand, it says, and fails.

use std::process::Command;

fn run(arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_shitty-screen-share"))
        .args(arguments)
        .env("XDG_CONFIG_HOME", std::env::temp_dir().join("sss-arguments"))
        .output()
        .unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (output.status.code(), text(&output.stdout), text(&output.stderr))
}

// Rule "fail loudly": a mistyped argument must not look like success.
// BREAK: arguments that are not understood print the help and report success.
#[test]
fn arguments_that_are_not_understood_fail() {
    for arguments in [&["--practise"][..], &["--practice", "--network"], &["--network", "x"]] {
        let (code, _, said) = run(arguments);
        assert_eq!(code, Some(1), "{arguments:?}");
        assert!(said.contains("cannot read those arguments"), "{arguments:?}: {said}");
    }
    let (code, help, _) = run(&["--help"]);
    assert_eq!(code, Some(0));
    assert!(help.contains("--practice"));
}

// Row A6, law L1: a network that is not a home network is refused by name.
// BREAK: the address given on the command line is not checked.
#[test]
fn a_network_that_is_not_a_home_network_is_refused() {
    for network in ["8.8.8.8/24", "10.0.0.1/0", "192.168.1.1", "192.168.1.1/33", "nonsense/24"] {
        let (code, _, said) = run(&["--practice", "--network", network]);
        assert_eq!(code, Some(1), "{network}");
        assert!(said.contains("is not a home network"), "{network}: {said}");
    }
}
