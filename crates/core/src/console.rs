//! What can be typed on the computer.

use crate::code::Code;

/// One line typed at the prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    /// With the figures typed after it, if they were four figures.
    Allow(Option<Code>),
    Deny,
    Stop,
    /// Open mode: lets phones in again after `stop`.
    Open,
    Quit,
    Unknown,
}

impl Word {
    /// Pure. Only these exact words, whatever the case, mean anything;
    /// `allow` may be followed by the figures the phone shows.
    pub fn typed(line: &str) -> Word {
        let line = line.trim().to_ascii_lowercase();
        let mut parts = line.split_ascii_whitespace();
        match (parts.next(), parts.next(), parts.next()) {
            (Some("allow"), figures, None) => Word::Allow(figures.and_then(Code::typed)),
            (Some("deny"), None, None) => Word::Deny,
            (Some("stop"), None, None) => Word::Stop,
            (Some("open"), None, None) => Word::Open,
            (Some("quit"), None, None) => Word::Quit,
            _ => Word::Unknown,
        }
    }
}
