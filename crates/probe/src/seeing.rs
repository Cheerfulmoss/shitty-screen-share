//! The probe's lines about frames (P3, P4, P5 and the second half of P7).
//! Built only with the `kde` feature.

use std::time::{Duration, Instant};

use sss_core::frame::Frame;
use sss_core::tuning::JPEG_QUALITY;
use sss_shell_desktop::frames::{Ended, Frames};
use sss_shell_desktop::portal::{Failure, Sharing};
use sss_shell_jpeg::encode;

use crate::report::Report;

/// How many frames P4 waits for, and how long it waits for each.
const FRAMES_WANTED: u32 = 60;
const FRAME_WAIT: Duration = Duration::from_secs(5);
/// How long after closing the probe watches for a frame that should not come.
const QUIET_AFTER_CLOSE: Duration = Duration::from_secs(2);

/// P3, P4, P5. Gives the frames back so that P7 can look at them after
/// the session is closed.
pub fn watch(report: &mut Report, sharing: &mut Sharing, size: &str) -> Option<Frames> {
    let Some(handle) = sharing.take_frames_handle() else {
        report.fail("P3", "KDE gave no handle for the frames");
        return None;
    };
    let frames = Frames::watch(handle, sharing.screen().stream);
    let first = match frames.next(FRAME_WAIT) {
        Ok(Some(frame)) => frame,
        Ok(None) => {
            report.fail("P3", &format!("no frame came in {FRAME_WAIT:?} ({size})"));
            return Some(frames);
        }
        Err(Ended) => {
            report.fail("P3", &format!("the frames ended before the first ({size})"));
            return Some(frames);
        }
    };
    let (width, height) = (first.width(), first.height());
    let layout = first.layout();
    report
        .pass("P3", &format!("the stream KDE gave: {size}; frames {width} x {height}, {layout:?}"));
    count_frames(report, &frames, (width, height));
    match encode(&first, JPEG_QUALITY) {
        Some(jpeg) => {
            let bytes = jpeg.bytes().len();
            report.pass("P5", &format!("one frame as a JPEG: {bytes} bytes (kept nowhere)"));
        }
        None => report.fail("P5", "a frame could not be made into a JPEG"),
    }
    Some(frames)
}

/// P4: 60 frames, how long they took, and whether each had the first one's
/// size. A still screen sends few frames; the pointer moving makes more.
fn count_frames(report: &mut Report, frames: &Frames, size: (u32, u32)) {
    println!("Move the mouse about for a few seconds, so that the screen changes.");
    let began = Instant::now();
    let (mut got, mut wrong_size) = (0u32, 0u32);
    while got < FRAMES_WANTED {
        match frames.next(FRAME_WAIT) {
            Ok(Some(frame)) => {
                got += 1;
                wrong_size += u32::from((frame.width(), frame.height()) != size);
            }
            Ok(None) | Err(Ended) => break,
        }
    }
    let took = began.elapsed().as_secs_f64();
    let said = format!(
        "{got} frames in {took:.1} s; {wrong_size} of another size; {} refused",
        frames.refused()
    );
    if got == FRAMES_WANTED && wrong_size == 0 {
        report.pass("P4", &said);
    } else {
        report.fail("P4", &said);
    }
}

/// P7: the session closed, and no frame came afterwards.
pub fn after_close(report: &mut Report, frames: Option<Frames>, closed: Result<(), Failure>) {
    if let Err(why) = closed {
        return report.fail("P7", &why);
    }
    let Some(frames) = frames else {
        return report.fail("P7", "the session closed, but there were no frames to watch");
    };
    // One frame may have been on its way already; after it, none.
    let _: Result<Option<Frame>, Ended> = frames.next(Duration::from_millis(500));
    let late = frames.next(QUIET_AFTER_CLOSE);
    let ended = frames.stop();
    match late {
        Ok(Some(_)) => report.fail("P7", "a frame still came after the session was closed"),
        Ok(None) => report.pass("P7", &format!("closed; no frame came after ({ended:?})")),
        Err(Ended) => report.pass("P7", &format!("closed; the frames ended ({ended:?})")),
    }
}
