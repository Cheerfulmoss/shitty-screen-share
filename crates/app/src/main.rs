//! shitty-screen-share: see and control this computer from a phone's
//! browser, on the home network only.

use std::io::{self, BufReader, IsTerminal};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use shitty_screen_share::{Parts, run};
use sss_core::arguments::{self, Asked, help};
use sss_core::desktop::Desktop;
use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_core::signal::Moment;
use sss_practice::PracticeDesktop;
use sss_shell_console::files::OwnFolder;
use sss_shell_console::networks::networks;
use sss_shell_console::signals::stop_when_asked;
use sss_shell_net::random_numbers;

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    let started = match arguments::read(&given) {
        Ok(Asked::Help) => {
            print!("{}", help());
            return ExitCode::SUCCESS;
        }
        Ok(Asked::Run { practice, open, network, port }) => share(practice, open, network, port),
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

fn share(practice: bool, open: bool, network: Option<Net>, port: u16) -> io::Result<()> {
    if sss_core::peer::TEST_PEERS {
        println!("TEST BUILD: this program also answers this computer itself.");
    }
    // Before anything else: which desktop is shared is said, or refused,
    // whatever the rest of the command line is.
    let desktop = desktop(practice, open)?;
    // Open mode's passphrase is made here, once, and never again.
    let phrase = if open { Some(Phrase::from_numbers(random_numbers()?)) } else { None };
    let network = match network {
        Some(named) => named,
        None => first_network()?,
    };
    let started = Instant::now();
    run(Parts {
        desktop,
        folder: OwnFolder::open()?,
        network,
        port,
        phrase,
        qr: io::stdout().is_terminal(),
        code_seed: random_numbers()?.iter().fold(0, |seed, &n| (seed << 11) ^ u64::from(n)),
        typed: Box::new(BufReader::new(io::stdin())),
        console: Box::new(io::stdout()),
        clock: Box::new(move || Moment(started.elapsed())),
        tick_every: Duration::from_secs(1),
        when_asked_to_stop: Box::new(stop_when_asked),
    })
}

/// The desktop to share: the drawn test card, or the real one through KDE.
fn desktop(practice: bool, open: bool) -> io::Result<Box<dyn Desktop>> {
    if practice {
        println!("PRACTICE: sharing a test card, not the real screen.");
        return Ok(Box::new(PracticeDesktop));
    }
    #[cfg(feature = "kde")]
    {
        let kde = sss_shell_desktop::kde::KdeDesktop::reach(open).map_err(io::Error::other)?;
        if open {
            println!("Sharing the REAL screen and pointer. KDE asks now, once: say yes to go on.");
        } else {
            println!("Sharing the REAL screen and pointer, once allowed here and in KDE's dialog.");
        }
        Ok(Box::new(kde))
    }
    #[cfg(not(feature = "kde"))]
    {
        // Only the KDE part has a share to keep in open mode.
        let _ = open;
        Err(io::Error::other("this build has no KDE part: only --practice works"))
    }
}

fn first_network() -> io::Result<Net> {
    let all = networks()?;
    let Some(&first) = all.first() else {
        let none = "this computer has no address on a home network (10.x, 172.16 to \
                    172.31.x, 192.168.x): name one with --network ADDRESS/PREFIX";
        return Err(io::Error::other(none));
    };
    for other in &all[1..] {
        println!("Also on {}: pass --network to serve that one instead.", other.addr());
    }
    Ok(first)
}
