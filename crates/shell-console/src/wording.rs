//! What the console says. Pure.

use sss_core::record::Ending;
use sss_core::signal::{Shown, Stage};

/// The words for one thing to show (row C1).
pub fn wording(shown: Shown) -> String {
    match shown {
        Shown::Question(peer) => format!(
            "\n{} asks to see and control this screen.\nType allow and the four figures the \
             phone shows, or deny, then Enter.",
            peer.addr()
        ),
        Shown::Stage { peer, stage } => format!("{}: {}", peer.addr(), stage_words(stage)),
        Shown::NothingAsking => "Nothing is asking.".to_owned(),
        Shown::WrongFigures => "Those are not the figures on the phone that is asking. Type \
                                allow and its four figures, like: allow 0123"
            .to_owned(),
        Shown::NothingToStop => "There is no session to stop.".to_owned(),
        Shown::Shut => "No phone is let in now. Type open to let phones in again.".to_owned(),
        Shown::Reopened => "Phones with the passphrase are let in again.".to_owned(),
        Shown::Words => "Words: allow, deny, stop, quit.".to_owned(),
        Shown::OpenWords => "Words: stop, open, quit.".to_owned(),
    }
}

fn stage_words(stage: Stage) -> &'static str {
    match stage {
        Stage::Approved => "approved. Now answer the screen-sharing question on this computer.",
        Stage::LetIn => "let in by its passphrase (open mode).",
        Stage::Live => "LIVE. It can see this screen and use the pointer. Type stop to end it.",
        Stage::Ended(Ending::Denied) => "denied.",
        Stage::Ended(Ending::NoAnswer) => "ended. Nobody answered in time.",
        Stage::Ended(Ending::StoppedOnComputer) => "ended. Stopped here.",
        Stage::Ended(Ending::DesktopDeclined) => "ended. The screen was not shared.",
        Stage::Ended(Ending::DesktopEnded) => "ended. Screen sharing was stopped.",
        Stage::Ended(Ending::PhoneLeft) => "ended. The phone left.",
        Stage::Ended(Ending::BadMessage) => "ended. The phone sent something not understood.",
        Stage::Ended(Ending::Quit) => "ended. The program is closing.",
    }
}
