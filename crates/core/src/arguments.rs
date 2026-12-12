//! What the command line asks for. Pure.

use std::net::Ipv4Addr;

use crate::peer::Net;
use crate::tuning::{PORT, PORT_LOWEST};

/// What was asked for on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Help,
    /// Run. With `practice`, a drawn test card stands in for the real
    /// screen. Without a network, the first home network the computer is
    /// on is served.
    /// With `open`, a phone is let in by a passphrase and not by a person
    /// at the computer (design 05).
    Run {
        practice: bool,
        open: bool,
        network: Option<Net>,
        port: u16,
    },
}

/// Why the command line cannot be followed. The text is for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotUnderstood(pub String);

/// The words shown for `--help`.
pub fn help() -> String {
    format!(
        "shitty-screen-share [--practice] [--open] [--network ADDRESS/PREFIX] [--port PORT]\n\n  \
         Shares this computer's screen and pointer with a phone on the home\n  \
         network, once allowed here and in KDE's own dialog.\n\n  \
         --practice   Share a drawn test card and a dot instead of the real screen\n               \
         and pointer.\n  \
         --open       Open mode, for when nobody is at this computer: a phone is\n               \
         let in by a passphrase, shown here when the program starts,\n               \
         with nobody typing allow. KDE's dialog is answered once, at\n               \
         the start. Less safe: whoever has the passphrase and is on\n               \
         the home network has the pointer.\n  \
         --network    The home network to serve, as this computer's address on it\n               \
         and its prefix, for example 192.168.20.180/24. Without it,\n               \
         the first home network the computer is on is used.\n  \
         --port       The port to listen on, {PORT_LOWEST} or above. Without it, {PORT}.\n  \
         --help       Show this.\n"
    )
}

/// Reads the arguments that follow the program's name. Each may be given
/// once; `--help` stands alone.
pub fn read(arguments: &[&str]) -> Result<Asked, NotUnderstood> {
    if matches!(arguments, ["--help"]) {
        return Ok(Asked::Help);
    }
    let (mut practice, mut open, mut network, mut port) = (false, false, None, None);
    let mut rest = arguments.iter().copied();
    while let Some(word) = rest.next() {
        let twice = match word {
            "--practice" => std::mem::replace(&mut practice, true),
            "--open" => std::mem::replace(&mut open, true),
            "--network" => network.replace(network_of(value_of(word, rest.next())?)?).is_some(),
            "--port" => port.replace(port_of(value_of(word, rest.next())?)?).is_some(),
            "--help" => return Err(NotUnderstood("--help must be given alone".into())),
            other => return Err(NotUnderstood(format!("{other} is not understood here"))),
        };
        if twice {
            return Err(NotUnderstood(format!("{word} is given twice")));
        }
    }
    Ok(Asked::Run { practice, open, network, port: port.unwrap_or(PORT) })
}

/// The value after a word. The next word of the command line is not one.
fn value_of<'a>(word: &str, value: Option<&'a str>) -> Result<&'a str, NotUnderstood> {
    value
        .filter(|value| !value.starts_with("--"))
        .ok_or_else(|| NotUnderstood(format!("{word} needs a value after it")))
}

/// A whole number written with digits only: no sign, no spaces.
fn number<T: std::str::FromStr>(text: &str) -> Option<T> {
    let plain = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    plain.then(|| text.parse().ok()).flatten()
}

fn network_of(text: &str) -> Result<Net, NotUnderstood> {
    let bad = || NotUnderstood(format!("{text} is not a home network like 192.168.1.5/24"));
    let (addr, prefix) = text.split_once('/').ok_or_else(bad)?;
    let addr: Ipv4Addr = addr.parse().map_err(|_| bad())?;
    Net::new(addr, number(prefix).ok_or_else(bad)?).map_err(|_| bad())
}

fn port_of(text: &str) -> Result<u16, NotUnderstood> {
    let bad = || NotUnderstood(format!("{text} is not a port from {PORT_LOWEST} to 65535"));
    number(text).filter(|port| *port >= PORT_LOWEST).ok_or_else(bad)
}
