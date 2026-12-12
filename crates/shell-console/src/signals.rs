//! Ctrl+C and its kin: being asked by the system to stop (ruling R10).

use std::io;
use std::thread;

use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
use signal_hook::iterator::Signals;
use sss_core::tuning::CLOSING_WAIT;

/// By long custom a program ended by a signal exits with 128 plus the
/// signal's number.
fn cut_off(signal: i32) -> ! {
    std::process::exit(128 + signal)
}

/// From now on, the first Ctrl+C (or the terminal closing, or the system
/// asking the program to end) calls `stop`, which should start closing
/// things the clean way. If the program is still running a short while
/// later, it is cut off. A second Ctrl+C cuts it off at once. Other
/// signals do not: a closing terminal often sends its signal twice.
pub fn stop_when_asked(stop: impl FnOnce() + Send + 'static) -> io::Result<()> {
    let mut signals = Signals::new([SIGINT, SIGTERM, SIGHUP])?;
    thread::Builder::new().name("signals".into()).spawn(move || {
        let mut asked = signals.forever();
        let Some(first) = asked.next() else { return };
        // The cut-off is set going before `stop` is called, so that it
        // holds even if `stop` itself were to hang.
        thread::spawn(move || {
            thread::sleep(CLOSING_WAIT);
            cut_off(first);
        });
        stop();
        if asked.any(|signal| signal == SIGINT) {
            cut_off(SIGINT);
        }
    })?;
    Ok(())
}
