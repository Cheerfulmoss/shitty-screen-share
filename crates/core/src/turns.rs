//! The line of things waiting for the desk (law L3). What the person at
//! the computer says goes ahead of anything a phone sent, and what phones
//! send has only so much room: a phone that sends faster than the desk
//! works is made to wait, and can neither delay `stop` nor fill memory.

use std::collections::VecDeque;

/// Two lines: one that goes first and always has room, and one for the
/// door, which is served in turn and holds at most `room` things.
#[derive(Debug)]
pub struct Turns<T> {
    ahead: VecDeque<T>,
    in_turn: VecDeque<T>,
    room: usize,
}

impl<T> Turns<T> {
    pub fn new(room: usize) -> Turns<T> {
        Turns { ahead: VecDeque::new(), in_turn: VecDeque::new(), room }
    }

    /// Mutates: `thing` will be taken before anything waiting in turn.
    pub fn put_ahead(&mut self, thing: T) {
        self.ahead.push_back(thing);
    }

    /// Mutates, if there is room; if not, gives `thing` back.
    pub fn put_in_turn(&mut self, thing: T) -> Result<(), T> {
        if self.in_turn.len() >= self.room {
            return Err(thing);
        }
        self.in_turn.push_back(thing);
        Ok(())
    }

    /// Mutates: takes the next thing, those put ahead first, each line in
    /// the order it was filled.
    pub fn take(&mut self) -> Option<T> {
        self.ahead.pop_front().or_else(|| self.in_turn.pop_front())
    }
}
