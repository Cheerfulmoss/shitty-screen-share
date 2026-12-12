//! The one home for every tunable, each with its reason.
//!
//! [ASSUMED] Every value here is a starting value from design 01, "Numbers".
//! None is measured yet. What would change one: a measurement on the owner's
//! network.

use std::time::Duration;

/// The port listened on. 8443 does not clash with lan-share.
pub const PORT: u16 = 8443;

/// How long a request waits for `allow`, and an approval for KDE (row B5).
pub const ANSWER_WAIT: Duration = Duration::from_secs(60);

/// Longest request line accepted, in bytes (row E2).
pub const REQUEST_LINE_MAX: usize = 2_048;

/// Longest request head accepted, in bytes (row E2).
pub const HEAD_MAX: usize = 8_192;

/// How long a connection may take to send its whole request head. Stops a
/// device from holding connections open by sending nothing.
pub const HEAD_WAIT: Duration = Duration::from_secs(5);

/// Connections served at once. One phone needs two; the rest is slack.
pub const CONNECTIONS_MAX: usize = 8;

/// Input messages accepted per second; the rest are dropped (row E5).
pub const INPUTS_PER_SECOND: u32 = 120;

/// Most frames sent per second. Keeps a slow phone from falling behind.
pub const FRAMES_PER_SECOND: u32 = 15;

/// JPEG quality, 1 to 100. Size against sharpness.
pub const JPEG_QUALITY: u8 = 70;

/// Longest side of a frame sent, in pixels. Size against sharpness.
pub const FRAME_LONGEST_SIDE: u32 = 1_600;

/// How long one write to the phone may stall before the phone counts as gone.
pub const WRITE_WAIT: Duration = Duration::from_secs(5);
