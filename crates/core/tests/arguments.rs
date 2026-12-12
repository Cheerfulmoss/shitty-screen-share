//! The command line, read strictly. Rule: fail loudly.

use std::net::Ipv4Addr;

use sss_core::arguments::{Asked, read};
use sss_core::peer::Net;

fn home() -> Net {
    Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()
}

// BREAK: the network or the port given is not the one used.
#[test]
fn what_is_asked_for_is_what_is_read() {
    let run = |practice, network, port| Ok(Asked::Run { practice, open: false, network, port });
    assert_eq!(read(&[]), run(false, None, 8443));
    assert_eq!(read(&["--practice"]), run(true, None, 8443));
    let full = ["--port", "9000", "--practice", "--network", "192.168.20.180/24"];
    assert_eq!(read(&full), run(true, Some(home()), 9000));
    assert_eq!(read(&["--network", "192.168.20.180/24"]), run(false, Some(home()), 8443));
    assert_eq!(read(&["--port", "9000"]), run(false, None, 9000));
    assert_eq!(read(&["--help"]), Ok(Asked::Help));
}

// BREAK: a word that is not understood is passed over.
#[test]
fn a_word_that_is_not_understood_is_refused() {
    let said = |arguments: &[&str]| read(arguments).unwrap_err().0;
    assert_eq!(said(&["--practise"]), "--practise is not understood here");
    assert_eq!(said(&["--practice", "extra"]), "extra is not understood here");
    assert_eq!(said(&["--practice", "--help"]), "--help must be given alone");
}

// Read strictly: the same word twice is a mistake, not "the last one wins".
// BREAK: a word given twice is accepted and one of the two is used.
#[test]
fn a_word_given_twice_is_refused() {
    let said = |arguments: &[&str]| read(arguments).unwrap_err().0;
    assert_eq!(said(&["--practice", "--practice"]), "--practice is given twice");
    assert_eq!(said(&["--practice", "--port", "9000", "--port", "9001"]), "--port is given twice");
    let twice = ["--practice", "--network", "10.0.0.1/8", "--network", "10.0.0.2/8"];
    assert_eq!(said(&twice), "--network is given twice");
}

// BREAK: a word that needs a value is accepted without one.
#[test]
fn a_word_without_its_value_is_refused() {
    let said = |arguments: &[&str]| read(arguments).unwrap_err().0;
    assert_eq!(said(&["--practice", "--port"]), "--port needs a value after it");
    assert_eq!(said(&["--practice", "--network"]), "--network needs a value after it");
    assert_eq!(said(&["--network", "--port", "9001"]), "--network needs a value after it");
}

// Row A6, law L1. Numbers are digits only: "+8" and "08" style spellings
// that a looser reading would take are refused.
// BREAK: a network that is not a home network is taken from the command line.
#[test]
fn a_network_that_is_not_a_home_network_is_refused() {
    let networks =
        ["8.8.8.8/24", "10.0.0.1/0", "192.168.1.1", "192.168.1.1/33", "x/24", "", "10.0.0.1/+8"];
    for network in networks {
        let said = read(&["--practice", "--network", network]).unwrap_err();
        assert!(said.0.ends_with("is not a home network like 192.168.1.5/24"), "{said:?}");
    }
}

// Ports under 1024 need special rights; the program never asks for them.
// BREAK: any number is taken as a port.
#[test]
fn a_port_must_be_an_ordinary_one_written_plainly() {
    for port in ["0", "80", "1023", "65536", "-1", "http", "", "+9000", " 9000"] {
        let said = read(&["--practice", "--port", port]).unwrap_err();
        assert!(said.0.ends_with("is not a port from 1024 to 65535"), "{port:?}: {said:?}");
    }
    assert!(read(&["--practice", "--port", "1024"]).is_ok());
    assert!(read(&["--practice", "--port", "65535"]).is_ok());
}

// BREAK: the help names a port the program does not use.
#[test]
fn the_help_names_the_real_port() {
    use sss_core::tuning::PORT;
    assert!(sss_core::arguments::help().contains(&format!("Without it, {PORT}.")));
}
