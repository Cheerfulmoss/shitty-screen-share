//! The main loop's inbox: the core's waiting line, shared between threads.

use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use sss_core::tuning::DOOR_EVENTS_WAITING_MAX;
use sss_core::turns::Turns;

pub struct Inbox<T>(Arc<Shared<T>>);

struct Shared<T> {
    state: Mutex<State<T>>,
    changed: Condvar,
}

struct State<T> {
    line: Turns<T>,
    closed: bool,
}

impl<T> Clone for Inbox<T> {
    fn clone(&self) -> Inbox<T> {
        Inbox(self.0.clone())
    }
}

impl<T> Inbox<T> {
    pub fn new() -> Inbox<T> {
        let state = State { line: Turns::new(DOOR_EVENTS_WAITING_MAX), closed: false };
        Inbox(Arc::new(Shared { state: Mutex::new(state), changed: Condvar::new() }))
    }

    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.0.state.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Puts a message ahead of everything from the door. Never waits.
    /// Says whether anyone is still there to take it.
    pub fn ahead(&self, message: T) -> bool {
        let mut state = self.state();
        if state.closed {
            return false;
        }
        state.line.put_ahead(message);
        self.0.changed.notify_all();
        true
    }

    /// Puts a message from the door in line, waiting for room: this is
    /// what makes a phone that sends too fast wait.
    pub fn in_turn(&self, mut message: T) {
        let mut state = self.state();
        while !state.closed {
            match state.line.put_in_turn(message) {
                Ok(()) => break,
                Err(back) => message = back,
            }
            state = self.0.changed.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
        self.0.changed.notify_all();
    }

    /// The next message, waiting until there is one.
    pub fn next(&self) -> T {
        let mut state = self.state();
        loop {
            if let Some(message) = state.line.take() {
                self.0.changed.notify_all();
                return message;
            }
            state = self.0.changed.wait(state).unwrap_or_else(|poisoned| poisoned.into_inner());
        }
    }

    /// From now on nothing is taken in, and nobody is left waiting for room.
    pub fn close(&self) {
        self.state().closed = true;
        self.0.changed.notify_all();
    }
}
