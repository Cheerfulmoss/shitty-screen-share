//! The command line, read strictly. Rule: fail loudly.

use std::net::Ipv4Addr;

use sss_core::arguments::{Asked, NotUnderstood, read};
use sss_core::peer::Net;

fn home() -> Net {
    Net::new(Ipv4Addr::new(192, 168, 20, 180), 24).unwrap()
}

// BREAK: the network or the port given is not the one used.
#[test]
fn what_is_asked_for_is_what_is_read() {
    assert_eq!(read(&["--practice"]), Ok(Asked::Practice { network: None, port: 8443 }));
    let full = ["--port", "9000", "--practice", "--network", "192.168.20.180/24"];
    assert_eq!(read(&full), Ok(Asked::Practice { network: Some(home()), port: 9000 }));
    assert_eq!(read(&[]), Ok(Asked::Help));
    assert_eq!(read(&["--help"]), Ok(Asked::Help));
}

// BREAK: a word that is not understood is passed over.
#[test]
fn a_word_that_is_not_understood_is_refused() {
    for arguments in [
        &["--practise"][..],
        &["--practice", "extra"],
        &["--practice", "--practice"],
        &["--practice", "--help"],
        &["--network", "192.168.20.180/24"],
        &["--port", "9000"],
    ] {
        assert!(read(arguments).is_err(), "{arguments:?}");
    }
    let said = read(&["--practise"]).unwrap_err();
    assert_eq!(said, NotUnderstood("--practise is not understood here".into()));
}

// Row A6, law L1.
// BREAK: a network that is not a home network is taken from the command line.
#[test]
fn a_network_that_is_not_a_home_network_is_refused() {
    for network in ["8.8.8.8/24", "10.0.0.1/0", "192.168.1.1", "192.168.1.1/33", "x/24", ""] {
        let said = read(&["--practice", "--network", network]).unwrap_err();
        assert!(said.0.ends_with("is not a home network like 192.168.1.5/24"), "{said:?}");
    }
    assert!(read(&["--practice", "--network"]).is_err());
}

// Ports under 1024 need special rights; the program never asks for them.
// BREAK: any number is taken as a port.
#[test]
fn a_port_must_be_an_ordinary_one() {
    for port in ["0", "80", "1023", "65536", "-1", "http", ""] {
        assert!(read(&["--practice", "--port", port]).is_err(), "{port:?}");
    }
    assert!(read(&["--practice", "--port", "1024"]).is_ok());
    assert!(read(&["--practice", "--port"]).is_err());
}
