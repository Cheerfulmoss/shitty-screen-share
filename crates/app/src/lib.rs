//! Joins the parts and carries out what the desk says. It decides nothing:
//! every `match` here turns one of the desk's actions into one call.

mod pump;

use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use sss_core::desk::{Desk, SessionNo};
use sss_core::desktop::{Desktop, Hands, Opened};
use sss_core::peer::Net;
use sss_core::record::Line;
use sss_core::signal::{Action, Event, Moment};
use sss_shell_console::files::OwnFolder;
use sss_shell_console::prompt::read_words;
use sss_shell_console::wording::wording;
use sss_shell_net::{Door, Opening};

/// Everything the program is made of.
pub struct Parts {
    pub desktop: Box<dyn Desktop>,
    pub folder: OwnFolder,
    /// The one network listened on and admitted.
    pub network: Net,
    pub port: u16,
    pub typed: Box<dyn BufRead + Send>,
    pub console: Box<dyn Write + Send>,
}

/// What reaches the main loop.
enum Message {
    Core(Event),
    Opened { session: SessionNo, opened: Opened },
    Declined { session: SessionNo, why: String },
}

struct Running {
    door: Door,
    folder: OwnFolder,
    console: Box<dyn Write + Send>,
    desktop: Arc<Mutex<Box<dyn Desktop>>>,
    hands: HashMap<SessionNo, Box<dyn Hands>>,
    inbox: Sender<Message>,
}

/// Runs until `quit` is typed. Mutates the world: this is the program.
pub fn run(parts: Parts) -> io::Result<()> {
    let (inbox, messages) = mpsc::channel();
    let mut running = Running::start(parts.desktop, parts.folder, parts.console, &inbox, {
        (parts.network, parts.port)
    })?;
    running.greet()?;
    let for_words = inbox.clone();
    read_words(parts.typed, move |word| for_words.send(Message::Core(Event::Typed(word))).is_ok());
    thread::spawn(move || {
        while inbox.send(Message::Core(Event::Tick)).is_ok() {
            thread::sleep(Duration::from_secs(1));
        }
    });
    let started = Instant::now();
    let mut desk = Desk::new();
    for message in messages {
        let event = running.take_in(message)?;
        for action in desk.handle(event, Moment(started.elapsed())) {
            if action == Action::Quit {
                return Ok(());
            }
            running.carry_out(action)?;
        }
    }
    Ok(())
}

impl Running {
    /// Makes the certificate if need be and opens the door.
    fn start(
        desktop: Box<dyn Desktop>,
        folder: OwnFolder,
        console: Box<dyn Write + Send>,
        inbox: &Sender<Message>,
        (network, port): (Net, u16),
    ) -> io::Result<Running> {
        let certificate = folder.certificate(network.addr())?;
        let opening = Opening {
            listen_on: network,
            nets: vec![network],
            port,
            certificate: certificate.certificate,
            key: certificate.key,
        };
        let for_door = inbox.clone();
        let door = Door::open(opening, move |event| drop(for_door.send(Message::Core(event))))?;
        Ok(Running {
            door,
            folder,
            console,
            desktop: Arc::new(Mutex::new(desktop)),
            hands: HashMap::new(),
            inbox: inbox.clone(),
        })
    }

    fn greet(&mut self) -> io::Result<()> {
        let host = self.door.host().to_owned();
        writeln!(self.console, "On the phone, open  https://{host}")?;
        writeln!(self.console, "Words: allow, deny, stop, quit.")?;
        self.folder.record(&Line::Listening { host })
    }

    /// Turns a message into the event the desk is told. Keeps the hands of
    /// a desktop that opened, so the desk's next word can reach them.
    fn take_in(&mut self, message: Message) -> io::Result<Event> {
        Ok(match message {
            Message::Core(event) => event,
            Message::Opened { session, opened } => {
                self.hands.insert(session, opened.hands);
                pump::start(opened.screen, session, self.inbox.clone());
                Event::DesktopOpened { session }
            }
            Message::Declined { session, why } => {
                writeln!(self.console, "The screen was not shared: {why}")?;
                Event::DesktopDeclined { session }
            }
        })
    }

    fn carry_out(&mut self, action: Action) -> io::Result<()> {
        match action {
            Action::Record(line) => self.folder.record(&line)?,
            Action::Show(shown) => writeln!(self.console, "{}", wording(shown))?,
            Action::Tell { conn, message } => self.door.tell(conn, message),
            Action::HangUp { conn } => self.door.hang_up(conn),
            Action::OpenDesktop { session } => self.open_desktop(session),
            Action::CloseDesktop { session } => {
                if let Some(hands) = self.hands.remove(&session) {
                    hands.close();
                }
            }
            Action::Apply(input) => {
                if let Some(hands) = self.hands.get_mut(&input.session()) {
                    hands.apply(input);
                }
            }
            Action::Quit => {}
        }
        Ok(())
    }

    /// Asks the desktop on a thread of its own: the person at the computer
    /// may take a while to answer, and the desk must stay free meanwhile.
    fn open_desktop(&mut self, session: SessionNo) {
        let (desktop, inbox) = (self.desktop.clone(), self.inbox.clone());
        thread::spawn(move || {
            let answer = match desktop.lock() {
                Ok(mut desktop) => desktop.open(),
                Err(_) => return,
            };
            let _ = inbox.send(match answer {
                Ok(opened) => Message::Opened { session, opened },
                Err(declined) => Message::Declined { session, why: declined.0 },
            });
        });
    }
}
