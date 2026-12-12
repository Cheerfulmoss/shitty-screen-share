//! The one home for every tunable, each with its reason.
//!
//! [ASSUMED] Most values here are starting values from design 01, "Numbers",
//! and are not measured. A few were changed after the owner tried the
//! program (the scroll strength, the pictures a second): those say so. What
//! would change one: a trial or a measurement on the owner's network.

use std::time::Duration;

/// The port listened on. 8443 does not clash with lan-share.
pub const PORT: u16 = 8443;

/// The lowest port that may be asked for. Lower ones need special rights,
/// which this program never asks for.
pub const PORT_LOWEST: u16 = 1024;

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

/// Connections served at once from one address. A phone needs two, briefly.
/// Keeps one device from taking every place at the door.
pub const CONNECTIONS_PER_ADDRESS: usize = 3;

/// Record lines a minute for things anyone on the network can cause without
/// approval (refusals, page loads, unanswered requests). The rest of that
/// minute is counted in one line. Keeps a device from filling the disk.
pub const RECORD_NOISE_PER_MINUTE: u32 = 60;

/// How many askings a minute are taken in ordinary mode; a further one is
/// turned away. Each asking is dealt four figures, and a device that could
/// ask without end would soon be dealt the figures some other phone is
/// showing. With this few, and the figures shown for a minute at most,
/// that chance is about one in a thousand.
pub const ASKINGS_PER_MINUTE: u32 = 12;

/// How long the door waits, when the program is closing or a phone has
/// broken the channel, for the last message to that phone to leave.
pub const LAST_WORDS_WAIT: Duration = Duration::from_millis(500);

/// Pointer moves and scrolls accepted in any one second; the rest are
/// dropped (rows E5, S3). Presses and releases are never dropped.
pub const INPUTS_PER_SECOND: u32 = 120;

/// How far the computer scrolls for the fingers' movement: at 100, by the
/// same share of the screen's points as the fingers moved of the picture
/// (row S2). The first guess, 30, was slow on the owner's desktop (rulings
/// log O5).
pub const SCROLL_STRENGTH_PERCENT: u32 = 100;

/// KDE's portal turns the up-and-down scroll it is given the other way
/// round before passing it on (read in its source, versions 6.5 to 6.8;
/// its newest source no longer does). So what is meant as "down" is handed
/// over as "up". [ASSUMED] for the owner's version until tried.
pub const KDE_TURNS_VERTICAL_SCROLL: bool = true;

/// Most frames sent per second. Keeps a slow phone from falling behind.
/// It was 15; the owner's eye wanted more (rulings log O7).
pub const FRAMES_PER_SECOND: u32 = 30;

/// JPEG quality, 1 to 100. Size against sharpness.
pub const JPEG_QUALITY: u8 = 70;

/// The least a part of the screen may measure each way, in ten-thousandths
/// of the screen (row V1). The phone's greatest zoom shows an eighth.
pub const PART_SMALLEST: u16 = 100;

/// How often the screen looks whether the phone asks for another part
/// while no new frame comes (row V5).
pub const PART_LOOK_EVERY: Duration = Duration::from_millis(50);

/// Longest side of a frame sent, in pixels. Size against sharpness.
pub const FRAME_LONGEST_SIDE: u32 = 1_600;

/// How long one wait for bytes from the phone lasts before the door looks
/// at that phone's mailbox again. It is the most a message to the phone
/// waits to leave.
pub const LOOK_AGAIN: Duration = Duration::from_millis(5);

/// How long the desktop is given to confirm that a session is closed
/// (design 02, row K6).
pub const DESKTOP_CLOSE_WAIT: Duration = Duration::from_secs(2);

/// How many events from the door may wait for the desk. Past it the door
/// waits, and so does the phone that is sending.
pub const DOOR_EVENTS_WAITING_MAX: usize = 64;

/// How long the desktop is given to take one input. Past it the session
/// is ended: a desktop that stalls must not stall the console with it.
pub const DESKTOP_INPUT_WAIT: Duration = Duration::from_secs(1);

/// How long the desktop is given to answer a question that needs no
/// person: what it offers, opening a session, handing over the frames.
pub const DESKTOP_ANSWER_WAIT: Duration = Duration::from_secs(10);

/// How often the phone is asked whether it is still there. A phone that
/// leaves the Wi-Fi says nothing; only its silence shows.
pub const PING_EVERY: Duration = Duration::from_secs(2);

/// How long a picture may go unanswered before the next is sent anyway.
/// After each picture the phone is asked whether it has it, and no other
/// picture is sent until it says so: on slow Wi-Fi the phone then gets
/// fewer pictures, each of them new, and not a queue of old ones.
pub const PICTURE_UNANSWERED_MAX: Duration = Duration::from_millis(500);

/// How long the phone may stay silent before it counts as gone. Three
/// questions go unanswered in this time.
pub const PHONE_SILENCE_MAX: Duration = Duration::from_secs(6);

/// How long the screen's frames are waited for before it is asked whether
/// every one that came had to be refused (row K5). A still screen sends
/// none, which is not a fault.
pub const STILL_SCREEN_WAIT: Duration = Duration::from_secs(1);

/// How long the program may take to close after Ctrl+C before it is cut
/// off (ruling R10).
pub const CLOSING_WAIT: Duration = Duration::from_secs(3);

/// How long the door waits before asking the system again, after the
/// system would not hand over a connection.
pub const ACCEPT_PAUSE: Duration = Duration::from_millis(50);

/// How long one write to the phone may stall before the phone counts as gone.
pub const WRITE_WAIT: Duration = Duration::from_secs(5);
