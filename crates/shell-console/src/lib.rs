//! The computer's side: what is typed, what is shown, and the program's
//! three own files. The only part that may touch the file system, and only
//! in `files` (design 00, row W3).

pub mod code;
pub mod files;
pub mod networks;
pub mod prompt;
pub mod signals;
pub mod wording;
