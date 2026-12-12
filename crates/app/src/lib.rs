//! Joins the parts and carries out what the desk says. It decides nothing:
//! every `match` here turns one of the desk's actions into one call.

mod inbox;
mod pump;
mod start;

use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use sss_core::console::Word;
use sss_core::desk::{Desk, PassedInput, SessionNo};
use sss_core::desktop::{Desktop, Hands, Opened, Withdrawal};
use sss_core::frame::Jpeg;
use sss_core::newest::Newest;
use sss_core::peer::Net;
use sss_core::phrase::Phrase;
use sss_core::record::Line;
use sss_core::signal::{Action, Event, Moment};
use sss_core::tuning::LAST_WORDS_WAIT;
use sss_shell_console::files::OwnFolder;
use sss_shell_console::prompt::read_words;
use sss_shell_console::wording::wording;
use sss_shell_net::Door;

use crate::inbox::Inbox;

/// Everything the program is made of.
pub struct Parts {
    pub desktop: Box<dyn Desktop>,
    pub folder: OwnFolder,
    /// The one network listened on and admitted.
    pub network: Net,
    pub port: u16,
    /// Open mode (design 05): the passphrase that lets a phone in with
    /// nobody typing `allow`. Without one, the program is not in open mode.
    pub phrase: Option<Phrase>,
    /// Whether the address is also drawn as a QR code: when the console
    /// is a terminal (design 06, row Q1).
    pub qr: bool,
    /// Where the figures for `allow` start from: random in the program.
    pub code_seed: u64,
    pub typed: Box<dyn BufRead + Send>,
    pub console: Box<dyn Write + Send>,
    /// The time since the program started. The program's only clock.
    pub clock: Box<dyn Fn() -> Moment + Send>,
    /// How often the desk is told that time has passed.
    pub tick_every: Duration,
    /// Arranges for the stopper it is given to be called when the system
    /// asks the program to stop (Ctrl+C and its kin).
    pub when_asked_to_stop: Box<dyn FnOnce(Stopper) -> io::Result<()> + Send>,
}

/// Starts the clean way out, as typing `quit` does.
pub type Stopper = Box<dyn FnOnce() + Send>;

/// The newest picture waiting for the desk, and the session it is from.
type Waiting = Arc<Mutex<Newest<(SessionNo, Jpeg)>>>;

/// What reaches the main loop.
enum Message {
    Core(Event),
    Opened {
        session: SessionNo,
        opened: Opened,
    },
    Declined {
        session: SessionNo,
        why: String,
    },
    /// Something went wrong with the desktop that the person at the
    /// computer should read.
    Trouble(String),
    /// A picture is in the waiting place. Only one of these is ever in
    /// the queue, so a stalled loop cannot pile pictures up.
    PictureWaiting,
}

struct Running {
    door: Door,
    folder: OwnFolder,
    console: Box<dyn Write + Send>,
    desktop: Arc<Mutex<Box<dyn Desktop>>>,
    hands: HashMap<SessionNo, Box<dyn Hands>>,
    /// Questions put to the desktop and not answered yet, each with the
    /// way to take it back.
    asking: HashMap<SessionNo, Withdrawal>,
    picture: Waiting,
    inbox: Inbox<Message>,
    console_gone: bool,
    record_gone: bool,
}

/// Runs until told to quit, by the keyboard or by the system. Mutates the
/// world: this is the program.
pub fn run(mut parts: Parts) -> io::Result<()> {
    let inbox = Inbox::new();
    // Before anything is opened or recorded, so that there is no moment at
    // which being asked to stop would kill the program without a trace.
    let (for_signals, stopped) = (inbox.clone(), Withdrawal::new());
    let starting = stopped.clone();
    let quit = move || {
        // While the desktop is still being asked at the start, nobody
        // reads the inbox: the question itself is taken back.
        starting.withdraw();
        for_signals.ahead(Message::Core(Event::Typed(Word::Quit)));
    };
    (parts.when_asked_to_stop)(Box::new(quit))?;
    if parts.phrase.is_some() && !start::ask_desktop_now(&mut *parts.desktop, &stopped)? {
        return Ok(());
    }
    let phrase = parts.phrase.clone();
    let mut running = Running {
        door: start::open_door(&parts.folder, parts.network, parts.port, phrase, &inbox)?,
        folder: parts.folder,
        console: parts.console,
        desktop: Arc::new(Mutex::new(parts.desktop)),
        hands: HashMap::new(),
        asking: HashMap::new(),
        picture: Arc::new(Mutex::new(Newest::empty())),
        inbox: inbox.clone(),
        console_gone: false,
        record_gone: false,
    };
    running.greet(parts.phrase.as_ref(), parts.qr)?;
    feed(&inbox, parts.typed, parts.tick_every);
    let seed = parts.code_seed;
    let desk = if parts.phrase.is_some() { Desk::for_open_mode(seed) } else { Desk::new(seed) };
    running.serve(desk, &inbox, &*parts.clock)
}

/// Starts feeding the inbox what is typed and the passing of time. Both
/// go ahead of anything from the door.
fn feed(inbox: &Inbox<Message>, typed: Box<dyn BufRead + Send>, tick_every: Duration) {
    let for_words = inbox.clone();
    read_words(typed, move |word| for_words.ahead(Message::Core(Event::Typed(word))));
    let for_ticks = inbox.clone();
    thread::spawn(move || {
        while for_ticks.ahead(Message::Core(Event::Tick)) {
            thread::sleep(tick_every);
        }
    });
}

impl Running {
    /// The program's loop: the desk is told what happened, and what it
    /// says to do is done, until it says to quit.
    fn serve(
        mut self,
        mut desk: Desk,
        inbox: &Inbox<Message>,
        clock: &dyn Fn() -> Moment,
    ) -> io::Result<()> {
        loop {
            let Some(event) = self.take_in(inbox.next())? else { continue };
            for action in desk.handle(event, clock()) {
                if action == Action::Quit {
                    // Closed first, so that no part of the door is left
                    // waiting for room in it.
                    inbox.close();
                    self.door.see_out_and_shut(LAST_WORDS_WAIT);
                    return Ok(());
                }
                self.carry_out(action)?;
            }
        }
    }

    /// Says where the phone is to go, and records that the door is open.
    fn greet(&mut self, phrase: Option<&Phrase>, qr: bool) -> io::Result<()> {
        let host = self.door.host().to_owned();
        for line in start::greeting(&host, phrase, qr) {
            writeln!(self.console, "{line}")?;
        }
        self.folder.record(&Line::Listening { host, open: phrase.is_some() })
    }

    /// Shows a line on the console. If the console is gone, nobody can
    /// see or stop a session any more, so that counts as `quit` (law L3);
    /// the rest of what is being done is still carried out.
    fn show(&mut self, line: &str) {
        if writeln!(self.console, "{line}").is_err()
            && !std::mem::replace(&mut self.console_gone, true)
        {
            self.inbox.ahead(Message::Core(Event::Typed(Word::Quit)));
        }
    }

    /// Writes a line of the record. If it cannot be written, that is said
    /// and counts as `quit`: the session is ended the clean way, with the
    /// button let up and the phone told, not dropped where it stands.
    fn record(&mut self, line: &Line) {
        if let Err(why) = self.folder.record(line)
            && !std::mem::replace(&mut self.record_gone, true)
        {
            self.show(&format!("The record cannot be written ({why}): stopping."));
            self.inbox.ahead(Message::Core(Event::Typed(Word::Quit)));
        }
    }

    /// Turns a message into the event the desk is told. Keeps the hands of
    /// a desktop that opened, so the desk's next word can reach them.
    fn take_in(&mut self, message: Message) -> io::Result<Option<Event>> {
        Ok(match message {
            Message::Core(event) => Some(event),
            Message::Opened { session, opened } => {
                self.asking.remove(&session);
                self.hands.insert(session, opened.hands);
                pump::start(opened.screen, session, self.picture.clone(), self.inbox.clone());
                Some(Event::DesktopOpened { session })
            }
            Message::Declined { session, why } => {
                // A question this program took back needs no telling:
                // the ending that took it back has been shown.
                let taken_back = self.asking.remove(&session).is_some_and(|q| q.is_withdrawn());
                if !taken_back {
                    self.show(&format!("The screen was not shared: {why}"));
                }
                Some(Event::DesktopDeclined { session })
            }
            Message::Trouble(why) => {
                self.show(&format!("The screen share: {why}"));
                None
            }
            Message::PictureWaiting => {
                let waiting = self.picture.lock().ok().and_then(|mut place| place.take());
                waiting.map(|(session, jpeg)| Event::Picture { session, jpeg })
            }
        })
    }

    fn carry_out(&mut self, action: Action) -> io::Result<()> {
        match action {
            Action::Record(line) => self.record(&line),
            Action::Show(shown) => self.show(&wording(shown)),
            Action::Tell { conn, message } => self.door.tell(conn, message),
            Action::HangUp { conn } => self.door.hang_up(conn),
            // With no record there is to be no session: the program is
            // already on its way out.
            Action::OpenDesktop { .. } if self.record_gone => {}
            Action::OpenDesktop { session } => self.open_desktop(session),
            Action::CloseDesktop { session } => self.close_desktop(session),
            Action::Apply(input) => self.apply(input),
            Action::Quit => {}
        }
        Ok(())
    }

    /// Open already: closes it. Still being asked: takes the question
    /// back, so no dialog is left on the screen.
    fn close_desktop(&mut self, session: SessionNo) {
        if let Some(hands) = self.hands.remove(&session) {
            if let Err(why) = hands.close() {
                self.show(&format!(
                    "Closing the screen share: {why}. Quit this program to be sure it has ended."
                ));
            }
        } else if let Some(question) = self.asking.get(&session) {
            question.withdraw();
        }
    }

    /// Hands that fail can do no more, so the desk is told that the
    /// desktop has ended; it ends the session as it does any other.
    fn apply(&mut self, input: PassedInput) {
        let session = input.session();
        let Some(hands) = self.hands.get_mut(&session) else { return };
        if let Err(why) = hands.apply(input) {
            self.show(&format!("The desktop did not take an input: {why}"));
            self.inbox.ahead(Message::Core(Event::DesktopEnded { session }));
        }
    }

    /// Asks the desktop on a thread of its own: the person at the computer
    /// may take a while to answer, and the desk must stay free meanwhile.
    fn open_desktop(&mut self, session: SessionNo) {
        let (desktop, inbox) = (self.desktop.clone(), self.inbox.clone());
        let withdrawal = Withdrawal::new();
        self.asking.insert(session, withdrawal.clone());
        thread::spawn(move || {
            let answer = match desktop.lock() {
                Ok(mut desktop) => desktop.open(&withdrawal).map_err(|declined| declined.0),
                Err(_) => Err("the desktop part failed earlier and cannot be asked".to_owned()),
            };
            inbox.ahead(match answer {
                Ok(opened) => Message::Opened { session, opened },
                Err(why) => Message::Declined { session, why },
            });
        });
    }
}
