//! The passphrase of open mode (design 05, rows O2 and O3). Pure.

use std::fmt;

/// The words a passphrase is made of: 2,048 common English words of three
/// to eight letters, one a line. (The list published with Bitcoin's
/// proposal 39, under the MIT licence.)
const WORDS: &str = include_str!("words.txt");

/// How many words make a passphrase.
pub const PHRASE_WORDS: usize = 6;

/// A passphrase: words joined by hyphens. It cannot be printed by
/// accident: only `words` gives it, and that is called for the console.
/// It is compared only by `is`, which takes its time evenly.
#[derive(Clone)]
pub struct Phrase(String);

impl Phrase {
    /// The passphrase these numbers pick. Pure: the numbers come from the
    /// system's randomness, each used for one word. The list's length is a
    /// power of two, so every word is as likely as every other.
    pub fn from_numbers(numbers: [u16; PHRASE_WORDS]) -> Phrase {
        let all: Vec<&str> = WORDS.lines().collect();
        let picked: Vec<&str> = numbers.iter().map(|n| all[usize::from(*n) % all.len()]).collect();
        Phrase(picked.join("-"))
    }

    /// The passphrase itself, for the person at the computer.
    pub fn words(&self) -> &str {
        &self.0
    }

    /// Whether `given` is this passphrase. Takes the same time however
    /// much of it is right, so that a guesser learns nothing from how long
    /// the answer takes (row O3).
    pub fn is(&self, given: &[u8]) -> bool {
        let own = self.0.as_bytes();
        let differing = own.iter().zip(given).fold(0u8, |so_far, (a, b)| so_far | (a ^ b));
        // The lengths are compared too: what is paired above stops at the
        // shorter of the two.
        own.len() == given.len() && differing == 0
    }

    /// The request head without the passphrase, if it starts by asking for
    /// a path under the right one: `GET /<phrase>` becomes `GET /`, and
    /// `GET /<phrase>/channel` becomes `GET /channel`. Nothing else of the
    /// head is looked at here.
    pub fn taken_from(&self, head: &[u8]) -> Option<Vec<u8>> {
        let after_get = head.strip_prefix(b"GET /")?;
        let (given, rest) = after_get.split_at_checked(self.0.len())?;
        let rest = match rest {
            [b' ', ..] => rest,
            [b'/', path @ ..] => path,
            _ => return None,
        };
        self.is(given).then(|| [b"GET /", rest].concat())
    }
}

impl fmt::Debug for Phrase {
    /// Never prints the passphrase itself.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Phrase(hidden)")
    }
}
