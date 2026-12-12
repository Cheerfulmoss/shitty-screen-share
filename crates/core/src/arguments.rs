//! What the command line asks for. Pure.

use std::net::Ipv4Addr;

use crate::peer::Net;
use crate::tuning::PORT;

/// What was asked for on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Help,
    /// Run in practice mode. Without a network, the first home network
    /// the computer is on is served.
    Practice {
        network: Option<Net>,
        port: u16,
    },
}

/// Why the command line cannot be followed. The text is for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotUnderstood(pub String);

pub const HELP: &str = "\
shitty-screen-share --practice [--network ADDRESS/PREFIX] [--port PORT]

  --practice   Share a drawn test card and a dot instead of the real screen
               and pointer. The only mode this build has: the KDE part is
               not built yet.
  --network    The home network to serve, as this computer's address on it
               and its prefix, for example 192.168.20.180/24. Without it,
               the first home network the computer is on is used.
  --port       The port to listen on. Without it, 8443.
";

/// Reads the arguments that follow the program's name.
pub fn read(arguments: &[&str]) -> Result<Asked, NotUnderstood> {
    if matches!(arguments, [] | ["--help"]) {
        return Ok(Asked::Help);
    }
    let (mut practice, mut network, mut port) = (false, None, PORT);
    let mut rest = arguments.iter();
    while let Some(&word) = rest.next() {
        match word {
            "--practice" if !practice => practice = true,
            "--network" if network.is_none() => network = Some(network_of(rest.next())?),
            "--port" => port = port_of(rest.next())?,
            other => return Err(NotUnderstood(format!("{other} is not understood here"))),
        }
    }
    if !practice {
        return Err(NotUnderstood("--practice is needed: this build has no other mode".into()));
    }
    Ok(Asked::Practice { network, port })
}

fn network_of(text: Option<&&str>) -> Result<Net, NotUnderstood> {
    let text = text.copied().unwrap_or("nothing");
    let bad = || NotUnderstood(format!("{text} is not a home network like 192.168.1.5/24"));
    let (addr, prefix) = text.split_once('/').ok_or_else(bad)?;
    let addr: Ipv4Addr = addr.parse().map_err(|_| bad())?;
    Net::new(addr, prefix.parse().map_err(|_| bad())?).map_err(|_| bad())
}

fn port_of(text: Option<&&str>) -> Result<u16, NotUnderstood> {
    let text = text.copied().unwrap_or("nothing");
    let bad = || NotUnderstood(format!("{text} is not a port from 1024 to 65535"));
    text.parse().ok().filter(|port| *port >= 1024).ok_or_else(bad)
}
