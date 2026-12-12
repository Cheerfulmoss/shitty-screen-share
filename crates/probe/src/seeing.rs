//! The probe's lines about frames (P3, P4, P5 and the second half of P7).
//! Built only with the `kde` feature.

use std::thread;
use std::time::{Duration, Instant};

use sss_core::frame::{Frame, Part};
use sss_core::tuning::JPEG_QUALITY;
use sss_shell_desktop::frames::{Ended, Frames};
use sss_shell_desktop::portal::{Failure, Sharing};
use sss_shell_jpeg::encode;

use crate::report::Report;

/// How many frames P4 waits for, and how long it waits for each.
const FRAMES_WANTED: u32 = 60;
const FRAME_WAIT: Duration = Duration::from_secs(5);
/// After closing: how long frames already on their way are given to
/// arrive, and then how long the probe watches for one that should not.
const SETTLE_AFTER_CLOSE: Duration = Duration::from_millis(500);
const QUIET_AFTER_CLOSE: Duration = Duration::from_secs(2);

/// The frames, and whether any was ever seen: P7 can only say "no frame
/// came after closing" about a stream that delivered some before.
pub struct Watched {
    frames: Frames,
    saw_frames: bool,
}

/// P3, P4, P5. Each of the three always gets its line.
pub fn watch(report: &mut Report, sharing: &mut Sharing, size: &str) -> Option<Watched> {
    let Some(handle) = sharing.take_frames_handle() else {
        report.fail("P3", "KDE gave no handle for the frames");
        report.skip("P4", "there are no frames to count");
        report.skip("P5", "there is no frame to turn into a JPEG");
        return None;
    };
    let frames = Frames::watch(handle, sharing.screen().stream);
    let first = match frames.next(FRAME_WAIT, Part::WHOLE, u32::MAX) {
        Ok(Some(frame)) => frame,
        Ok(None) | Err(Ended) => {
            let standing = frames.standing();
            report
                .fail("P3", &format!("no first frame within {FRAME_WAIT:?} ({size}; {standing})"));
            report.skip("P4", "there are no frames to count");
            report.skip("P5", "there is no frame to turn into a JPEG");
            return Some(Watched { frames, saw_frames: false });
        }
    };
    let (width, height, layout) = (first.width(), first.height(), first.layout());
    let standing = frames.standing();
    let said = format!("{size}; frames {width} x {height} pixels, {layout:?}; {standing}");
    report.pass("P3", &format!("the stream KDE gave: {said}"));
    count_frames(report, &frames, (width, height));
    match encode(&first, JPEG_QUALITY) {
        Some(jpeg) => {
            let bytes = jpeg.bytes().len();
            report.pass("P5", &format!("one frame as a JPEG: {bytes} bytes (kept nowhere)"));
        }
        None => report.fail("P5", "a frame could not be made into a JPEG"),
    }
    Some(Watched { frames, saw_frames: true })
}

/// P4: 60 more frames, how long they took, and whether each had the first
/// one's size. A still screen sends few frames; a moving pointer makes more.
fn count_frames(report: &mut Report, frames: &Frames, size: (u32, u32)) {
    println!("Move the mouse about for a few seconds, so that the screen changes.");
    let began = Instant::now();
    let (mut got, mut wrong_size) = (0u32, 0u32);
    while got < FRAMES_WANTED {
        match frames.next(FRAME_WAIT, Part::WHOLE, u32::MAX) {
            Ok(Some(frame)) => {
                got += 1;
                wrong_size += u32::from((frame.width(), frame.height()) != size);
            }
            Ok(None) | Err(Ended) => break,
        }
    }
    let took = began.elapsed().as_secs_f64();
    let standing = frames.standing();
    let said = format!("{got} frames in {took:.1} s; {wrong_size} of another size; {standing}");
    if got == FRAMES_WANTED && wrong_size == 0 {
        report.pass("P4", &said);
    } else {
        report.fail("P4", &said);
    }
}

/// P7: the session closed, and no frame came afterwards.
pub fn after_close(report: &mut Report, watched: Option<Watched>, closed: Result<(), Failure>) {
    let Some(Watched { frames, saw_frames }) = watched else {
        return report
            .fail("P7", &format!("closing said {closed:?}; there were no frames to watch"));
    };
    // Frames already on their way when the session closed may still land.
    // They are let in and thrown away; any frame after that is one too many.
    thread::sleep(SETTLE_AFTER_CLOSE);
    let _: Result<Option<Frame>, Ended> = frames.next(Duration::ZERO, Part::WHOLE, u32::MAX);
    let late = frames.next(QUIET_AFTER_CLOSE, Part::WHOLE, u32::MAX);
    let standing = frames.standing();
    match (closed, late) {
        (Err(why), _) => report.fail("P7", &format!("{why} ({standing})")),
        (Ok(()), Ok(Some(_))) => {
            report.fail("P7", &format!("a frame still came after the session closed ({standing})"));
        }
        (Ok(()), _) if !saw_frames => {
            report.fail("P7", &format!("closed, but no frame was ever seen ({standing})"));
        }
        (Ok(()), _) => report.pass("P7", &format!("closed; no frame came after ({standing})")),
    }
}
