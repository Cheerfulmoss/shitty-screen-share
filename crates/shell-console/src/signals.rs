//! Ctrl+C and its kin: being asked by the system to stop (ruling R10).

use std::io;
use std::thread;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use sss_core::tuning::CLOSING_WAIT;

/// The exit code of a program ended by Ctrl+C, by long custom.
const CUT_OFF: i32 = 130;

/// From now on, the first Ctrl+C (or the terminal closing, or the system
/// asking the program to end) calls `stop`, which should close things the
/// clean way. If the program is still running a short while later, or a
/// second Ctrl+C comes, it is cut off there and then.
pub fn stop_when_asked(stop: impl FnOnce() + Send + 'static) -> io::Result<()> {
    let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
    thread::Builder::new().name("signals".into()).spawn(move || {
        let mut asked = signals.forever();
        if asked.next().is_none() {
            return;
        }
        stop();
        thread::spawn(|| {
            thread::sleep(CLOSING_WAIT);
            std::process::exit(CUT_OFF);
        });
        if asked.next().is_some() {
            std::process::exit(CUT_OFF);
        }
    })?;
    Ok(())
}
