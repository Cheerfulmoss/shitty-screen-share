//! shitty-screen-share: see and control this computer from a phone's
//! browser, on the home network only.

use std::io::{self, BufReader};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use shitty_screen_share::{Parts, run};
use sss_core::arguments::{self, Asked, help};
use sss_core::peer::Net;
use sss_core::signal::Moment;
use sss_practice::PracticeDesktop;
use sss_shell_console::files::OwnFolder;
use sss_shell_console::networks::networks;
use sss_shell_console::signals::stop_when_asked;

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    let started = match arguments::read(&given) {
        Ok(Asked::Help) => {
            print!("{}", help());
            return ExitCode::SUCCESS;
        }
        Ok(Asked::Practice { network, port }) => practice(network, port),
        Err(why) => Err(io::Error::other(format!("{}\n\n{}", why.0, help()))),
    };
    match started {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("shitty-screen-share: {why}");
            ExitCode::FAILURE
        }
    }
}

fn practice(network: Option<Net>, port: u16) -> io::Result<()> {
    let network = match network {
        Some(named) => named,
        None => first_network()?,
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
        port,
        typed: Box::new(BufReader::new(io::stdin())),
        console: Box::new(io::stdout()),
        clock: Box::new(move || Moment(started.elapsed())),
        tick_every: Duration::from_secs(1),
        when_asked_to_stop: Box::new(stop_when_asked),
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
