//! Reads what is typed on the computer.

use std::io::BufRead;
use std::thread::{self, JoinHandle};

use sss_core::console::Word;

/// Starts reading lines from `typed`, handing each on as a word. Stops when
/// `tell` gives `false`. When the typing ends, or cannot be read, it says
/// `quit`: with no keyboard nobody could stop a session (law L3).
pub fn read_words(
    typed: impl BufRead + Send + 'static,
    tell: impl Fn(Word) -> bool + Send + 'static,
) -> JoinHandle<()> {
    thread::spawn(move || {
        for line in typed.lines() {
            let Ok(line) = line else { break };
            if !tell(Word::typed(&line)) {
                return;
            }
        }
        tell(Word::Quit);
    })
}
