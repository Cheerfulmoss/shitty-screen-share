//! Carries frames from the screen to the desk, as JPEG pictures.

use std::thread;
use std::time::{Duration, Instant};

use sss_core::desk::SessionNo;
use sss_core::desktop::{Screen, ScreenOver};
use sss_core::signal::Event;
use sss_core::tuning::{FRAME_LONGEST_SIDE, FRAMES_PER_SECOND, JPEG_QUALITY};
use sss_shell_jpeg::encode;

use crate::inbox::Inbox;
use crate::{Message, Waiting};

/// Starts carrying frames until the screen ends or the program does. Each
/// picture goes into the one waiting place, replacing any the desk has not
/// taken yet (rows F1, F2).
pub fn start(
    mut screen: Box<dyn Screen>,
    session: SessionNo,
    waiting: Waiting,
    inbox: Inbox<Message>,
) {
    let between = Duration::from_secs(1) / FRAMES_PER_SECOND;
    thread::spawn(move || {
        loop {
            let began = Instant::now();
            let frame = match screen.next_frame() {
                Ok(frame) => frame,
                Err(ScreenOver(why)) => {
                    // Said before the ending, so the console shows them
                    // in that order.
                    why.map(|why| inbox.ahead(Message::Trouble(why)));
                    break;
                }
            };
            // The screens cut their frames to size themselves, so this
            // shrinking does nothing then. It is done here all the same,
            // so that no screen can send a picture too large.
            let Some(jpeg) = encode(&frame.shrunk_to(FRAME_LONGEST_SIDE), JPEG_QUALITY) else {
                inbox.ahead(Message::Trouble("a picture could not be made of the screen".into()));
                break;
            };
            let Ok(mut place) = waiting.lock() else { break };
            let was_empty = place.put((session, jpeg));
            drop(place);
            if was_empty && !inbox.ahead(Message::PictureWaiting) {
                return;
            }
            thread::sleep(between.saturating_sub(began.elapsed()));
        }
        inbox.ahead(Message::Core(Event::DesktopEnded { session }));
    });
}
