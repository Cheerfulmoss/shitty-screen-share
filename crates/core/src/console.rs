//! What can be typed on the computer.

/// One line typed at the prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    Allow,
    Deny,
    Stop,
    Quit,
    Unknown,
}

impl Word {
    /// Pure. Only these exact words, whatever the case, mean anything.
    pub fn typed(line: &str) -> Word {
        match line.trim().to_ascii_lowercase().as_str() {
            "allow" => Word::Allow,
            "deny" => Word::Deny,
            "stop" => Word::Stop,
            "quit" => Word::Quit,
            _ => Word::Unknown,
        }
    }
}
