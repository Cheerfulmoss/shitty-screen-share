//! The four figures that tie a typed `allow` to the phone it is meant for.
//!
//! The console knows a phone only by its address, which another device
//! can borrow. So each asking gets figures of its own, shown on that
//! phone alone, and `allow` counts only with them: whoever is at the
//! computer allows the phone in their hand and no other. Pure.

/// Four figures, 0000 to 9999.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Code(u16);

impl Code {
    /// The figures as they are shown and typed.
    pub fn figures(self) -> String {
        format!("{:04}", self.0)
    }

    /// The code that was typed, if it is exactly four figures.
    pub fn typed(text: &str) -> Option<Code> {
        let four = text.len() == 4 && text.bytes().all(|byte| byte.is_ascii_digit());
        if four { text.parse().ok().map(Code) } else { None }
    }

    pub(crate) fn bytes(self) -> [u8; 2] {
        self.0.to_be_bytes()
    }
}

/// Where the codes come from: a run of numbers that starts from a seed.
/// The program seeds it from the system's random numbers when it starts.
/// The codes need not be secret from the phone that is shown them; they
/// need only differ from asking to asking in a way nobody can arrange.
#[derive(Debug, Default)]
pub struct Codes(u64);

impl Codes {
    pub fn seeded(seed: u64) -> Codes {
        Codes(seed)
    }

    /// Mutates: the next code. The mixing is the well-known "splitmix64".
    pub(crate) fn next(&mut self) -> Code {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Code(((mixed ^ (mixed >> 31)) % 10_000) as u16)
    }
}
