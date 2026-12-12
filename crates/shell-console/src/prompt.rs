//! Reads what is typed on the computer.

use std::io::BufRead;
use std::thread::{self, JoinHandle};

use sss_core::console::Word;

/// Starts reading lines from `typed`, handing each on as a word. Ends when
/// the input ends or `tell` says to stop by giving `false`.
pub fn read_words(
    typed: impl BufRead + Send + 'static,
    tell: impl Fn(Word) -> bool + Send + 'static,
) -> JoinHandle<()> {
    thread::spawn(move || {
        for line in typed.lines() {
            let Ok(line) = line else { return };
            if !tell(Word::typed(&line)) {
                return;
            }
        }
    })
}
