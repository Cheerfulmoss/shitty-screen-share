//! sss-probe: finds out, on the owner's computer, whether KDE does what
//! shitty-screen-share needs (design 02, step 2a). It talks to nothing on
//! the network, keeps nothing, and clicks nothing. Its output is meant to
//! be pasted back whole.

mod report;
#[cfg(feature = "kde")]
mod seeing;

use std::process::ExitCode;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use report::{Report, asked_yes};
use sss_shell_desktop::portal::{Portal, Sharing};

/// How far from the middle the pointer is moved, in points, and how long
/// it rests at each corner.
const SQUARE_REACH: f64 = 60.0;
const SQUARE_REST: Duration = Duration::from_millis(300);
/// How long the second question is left on the screen before it is
/// withdrawn, and how long its withdrawal may take.
const WITHDRAW_AFTER: Duration = Duration::from_secs(3);
const WITHDRAW_WITHIN: Duration = Duration::from_secs(10);

fn main() -> ExitCode {
    println!("sss-probe: does KDE do what shitty-screen-share needs?");
    println!("It talks to nothing on the network, keeps nothing and clicks nothing.");
    let said = |name: &str| std::env::var(name).unwrap_or_else(|_| "(not set)".into());
    println!("session: {} on {}", said("XDG_SESSION_TYPE"), said("XDG_CURRENT_DESKTOP"));
    println!("frames: {}\n", if cfg!(feature = "kde") { "built in" } else { "NOT built in" });
    let mut report = Report::default();
    probe(&mut report);
    println!("\n{}", report.summary());
    println!("Please paste everything above back.");
    if report.all_passed() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn probe(report: &mut Report) {
    let portal = match Portal::reach() {
        Ok(portal) => portal,
        Err(why) => return report.fail("P1", &why),
    };
    let (remote, cast) = portal.versions();
    report.pass(
        "P1",
        &format!("the portal answers: remote control v{remote}, screen sharing v{cast}"),
    );
    if let Some(sharing) = share_a_screen(report, &portal) {
        look_and_move(report, sharing);
        withdraw_a_question(report, &portal);
    }
}

/// P2: KDE asks, and the owner says yes.
fn share_a_screen(report: &mut Report, portal: &Arc<Portal>) -> Option<Sharing> {
    println!("\nKDE will now ask to share a screen and allow control.");
    println!("Pick ONE screen, allow it, and confirm.");
    match portal.prepare().and_then(|question| question.wait_for_answer()) {
        Ok(sharing) => {
            report.pass("P2", "KDE's dialog was answered with yes");
            Some(sharing)
        }
        Err(why) => {
            report.fail("P2", &why);
            None
        }
    }
}

/// P3 to P7: what the stream is, its frames, the pointer, and closing.
// Only the frames half changes `sharing`, by taking the frames' handle.
#[cfg_attr(not(feature = "kde"), allow(unused_mut))]
fn look_and_move(report: &mut Report, mut sharing: Sharing) {
    let screen = sharing.screen();
    let size = format!("{} x {} points, stream {}", screen.width, screen.height, screen.stream);
    #[cfg(feature = "kde")]
    let frames = seeing::watch(report, &mut sharing, &size);
    #[cfg(not(feature = "kde"))]
    {
        report.pass("P3", &format!("the stream KDE gave: {size} (pixel layout not looked at)"));
        report.skip("P4", "this probe was built without frames");
        report.skip("P5", "this probe was built without frames");
    }
    move_in_a_square(report, &sharing);
    let closed = sharing.close();
    #[cfg(feature = "kde")]
    seeing::after_close(report, frames, closed);
    #[cfg(not(feature = "kde"))]
    match closed {
        Ok(()) => report.pass("P7", "the session closed (frames after it not looked at)"),
        Err(why) => report.fail("P7", &why),
    }
}

/// P6: the pointer goes round a small square about the middle of the
/// screen and comes back to the middle. Nothing is clicked.
fn move_in_a_square(report: &mut Report, sharing: &Sharing) {
    let screen = sharing.screen();
    let (mid_x, mid_y) = (f64::from(screen.width) / 2.0, f64::from(screen.height) / 2.0);
    println!("\nWatch the pointer: it should trace a small square in the middle of the screen.");
    thread::sleep(Duration::from_secs(2));
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (0.0, 0.0)];
    for (across, down) in corners {
        let moved = sharing.move_to(mid_x + across * SQUARE_REACH, mid_y + down * SQUARE_REACH);
        if let Err(why) = moved {
            return report.fail("P6", &why);
        }
        thread::sleep(SQUARE_REST);
    }
    if asked_yes("Did the pointer trace a square in the middle of the shared screen?") {
        report.pass("P6", "the pointer moved where it was sent, the owner says");
    } else {
        report.fail("P6", "the moves were accepted, but the owner did not see the square");
    }
}

/// P8: a question that is asked and then taken back goes away by itself.
fn withdraw_a_question(report: &mut Report, portal: &Arc<Portal>) {
    println!("\nKDE will ask once more. Do NOT answer this one.");
    println!("It should go away by itself after about 3 seconds.");
    let question = match portal.prepare() {
        Ok(question) => question,
        Err(why) => return report.fail("P8", &why),
    };
    let withdrawer = question.withdrawer();
    let taking_back = thread::spawn(move || {
        thread::sleep(WITHDRAW_AFTER);
        withdrawer.withdraw()
    });
    let began = Instant::now();
    let answer = question.wait_for_answer();
    let took = began.elapsed();
    let taken_back =
        taking_back.join().unwrap_or_else(|_| Err("the withdrawing thread failed".into()));
    let said = format!("waited {:.1} s; withdrawing said {taken_back:?}", took.as_secs_f64());
    match answer {
        Ok(sharing) => {
            let _ = sharing.close();
            report.fail("P8", &format!("the question was answered with yes instead ({said})"));
        }
        Err(_) if took > WITHDRAW_WITHIN => report.fail("P8", &format!("too slow ({said})")),
        Err(why) if asked_yes("Did that dialog go away by itself?") => {
            report
                .pass("P8", &format!("a withdrawn question goes away ({said}; ended with: {why})"));
        }
        Err(why) => report.fail("P8", &format!("the dialog stayed ({said}; ended with: {why})")),
    }
}
