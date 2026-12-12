//! shitty-screen-share: see and control this computer from a phone's
//! browser, on the home network only.

use std::io::{self, BufReader};
use std::net::Ipv4Addr;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use shitty_screen_share::{Parts, run};
use sss_core::peer::Net;
use sss_core::signal::Moment;
use sss_core::tuning::PORT;
use sss_practice::PracticeDesktop;
use sss_shell_console::files::OwnFolder;
use sss_shell_console::networks::networks;

const HELP: &str = "\
shitty-screen-share --practice [--network ADDRESS/PREFIX]

  --practice   Share a drawn test card and a dot instead of the real screen
               and pointer. The only mode this build has: the KDE part is
               not built yet.
  --network    The home network to serve, as this computer's address on it
               and its prefix, for example 192.168.20.180/24. Without it,
               the first home network the computer is on is used.
";

fn main() -> ExitCode {
    match start(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("shitty-screen-share: {why}");
            ExitCode::FAILURE
        }
    }
}

fn start(args: Vec<String>) -> io::Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let network = match args.as_slice() {
        ["--practice"] => first_network()?,
        ["--practice", "--network", text] | ["--network", text, "--practice"] => named(text)?,
        [] | ["--help"] => {
            print!("{HELP}");
            return Ok(());
        }
        _ => return Err(io::Error::other(format!("cannot read those arguments.\n\n{HELP}"))),
    };
    if cfg!(feature = "test-peers") {
        println!("TEST BUILD: this program also answers this computer itself.");
    }
    println!("PRACTICE: sharing a test card, not the real screen.");
    let started = Instant::now();
    run(Parts {
        desktop: Box::new(PracticeDesktop),
        folder: OwnFolder::open()?,
        network,
        port: PORT,
        typed: Box::new(BufReader::new(io::stdin())),
        console: Box::new(io::stdout()),
        clock: Box::new(move || Moment(started.elapsed())),
        tick_every: Duration::from_secs(1),
    })
}

fn first_network() -> io::Result<Net> {
    let all = networks()?;
    let Some(&first) = all.first() else {
        return Err(io::Error::other("this computer is on no home network"));
    };
    for other in &all[1..] {
        println!("Also on {}: pass --network to serve that one instead.", other.addr());
    }
    Ok(first)
}

fn named(text: &str) -> io::Result<Net> {
    let bad = || io::Error::other(format!("{text} is not a home network like 192.168.1.5/24"));
    let (addr, prefix) = text.split_once('/').ok_or_else(bad)?;
    let addr: Ipv4Addr = addr.parse().map_err(|_| bad())?;
    Net::new(addr, prefix.parse().map_err(|_| bad())?).map_err(|_| bad())
}
