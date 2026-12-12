//! What is done once, before the program's loop begins.

use std::io;

use sss_core::desktop::{Declined, Desktop, Withdrawal};
use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_shell_console::code::code_of;
use sss_shell_console::files::OwnFolder;
use sss_shell_net::{Door, Opening};

use crate::Message;
use crate::inbox::Inbox;

/// Open mode (row O7): the desktop is asked to share now, while the person
/// who started the program is still at the computer to answer, and the
/// session that opens is closed again at once. A desktop that keeps its
/// share keeps it from here on.
/// Being asked to stop takes the question back (`stopped`); the answer is
/// then `false`, and no fault: nothing was opened or recorded yet.
pub fn ask_desktop_now(desktop: &mut dyn Desktop, stopped: &Withdrawal) -> io::Result<bool> {
    let needed = "open mode needs the screen shared from the start";
    let opened = match desktop.open(stopped) {
        Ok(opened) => opened,
        Err(_) if stopped.is_withdrawn() => return Ok(false),
        Err(Declined(why)) => return Err(io::Error::other(format!("{needed}: {why}"))),
    };
    drop(opened.screen);
    let closed = opened.hands.close();
    closed
        .map(|()| !stopped.is_withdrawn())
        .map_err(|why| io::Error::other(format!("{needed}: {why}")))
}

/// Makes the certificate if need be and opens the door on the one network.
pub fn open_door(
    folder: &OwnFolder,
    network: Net,
    port: u16,
    phrase: Option<Phrase>,
    inbox: &Inbox<Message>,
) -> io::Result<Door> {
    let certificate = folder.certificate(network.addr())?;
    let opening = Opening {
        listen_on: network,
        nets: vec![network],
        port,
        certificate: certificate.certificate,
        key: certificate.key,
        phrase,
    };
    let inbox = inbox.clone();
    Door::open(opening, move |event| inbox.in_turn(Message::Core(event))).map_err(|why| {
        io::Error::other(format!("cannot listen on {}, port {port}: {why}", network.addr()))
    })
}

/// What the console says when the door is open: where the phone is to go,
/// as words and, if asked, as a QR code of exactly those words; and what
/// can be typed. The passphrase is shown here and nowhere else (row O2).
pub fn greeting(host: &str, phrase: Option<&Phrase>, qr: bool) -> Vec<String> {
    let address = match phrase {
        Some(phrase) => format!("https://{host}/{}", phrase.words()),
        None => format!("https://{host}"),
    };
    let mut lines = Vec::new();
    if phrase.is_some() {
        lines.push("OPEN MODE: nobody needs to be at this computer.".to_owned());
        lines.push("Whoever opens this address on the home network gets in:".to_owned());
    }
    lines.push(format!("On the phone, open  {address}"));
    if qr {
        let no_code = || vec!["(This address is too long to draw as a QR code.)".to_owned()];
        lines.extend(code_of(&address).unwrap_or_else(no_code));
    }
    let words = if phrase.is_some() { "stop, open, quit" } else { "allow, deny, stop, quit" };
    lines.push(format!("Words: {words}."));
    lines
}
