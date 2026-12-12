//! Carries frames from the screen to the desk, as JPEG pictures.

use std::sync::mpsc::Sender;
use std::thread;
use std::time::{Duration, Instant};

use sss_core::desk::SessionNo;
use sss_core::desktop::Screen;
use sss_core::signal::Event;
use sss_core::tuning::{FRAME_LONGEST_SIDE, FRAMES_PER_SECOND, JPEG_QUALITY};
use sss_shell_jpeg::encode;

use crate::Message;

/// Starts carrying frames until the screen ends or the program does.
pub fn start(mut screen: Box<dyn Screen>, session: SessionNo, inbox: Sender<Message>) {
    let between = Duration::from_secs(1) / FRAMES_PER_SECOND;
    thread::spawn(move || {
        loop {
            let began = Instant::now();
            let Some(frame) = screen.next_frame() else {
                break;
            };
            let Some(jpeg) = encode(&frame.shrunk_to(FRAME_LONGEST_SIDE), JPEG_QUALITY) else {
                break;
            };
            if inbox
                .send(Message::Core(Event::Picture { session, jpeg }))
                .is_err()
            {
                return;
            }
            thread::sleep(between.saturating_sub(began.elapsed()));
        }
        let _ = inbox.send(Message::Core(Event::DesktopEnded { session }));
    });
}
