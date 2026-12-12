//! What is done once, before the program's loop begins.

use std::io;

use sss_core::desktop::{Declined, Desktop, Withdrawal};
use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_shell_console::files::OwnFolder;
use sss_shell_net::{Door, Opening};

use crate::Message;
use crate::inbox::Inbox;

/// Open mode (row O7): the desktop is asked to share now, while the person
/// who started the program is still at the computer to answer, and the
/// session that opens is closed again at once. A desktop that keeps its
/// share keeps it from here on.
pub fn ask_desktop_now(desktop: &mut dyn Desktop) -> io::Result<()> {
    let needed = "open mode needs the screen shared from the start";
    let opened = desktop
        .open(&Withdrawal::new())
        .map_err(|Declined(why)| io::Error::other(format!("{needed}: {why}")))?;
    drop(opened.screen);
    opened.hands.close().map_err(|why| io::Error::other(format!("{needed}: {why}")))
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
