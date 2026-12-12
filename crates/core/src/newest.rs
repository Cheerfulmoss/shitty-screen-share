//! A place that holds only the newest thing put in it (rows F1, F2).

/// Holds at most one value. Putting a second replaces the first, so a slow
/// reader gets the newest and the older ones are dropped, never queued.
#[derive(Debug)]
pub struct Newest<T>(Option<T>);

impl<T> Newest<T> {
    pub const fn empty() -> Newest<T> {
        Newest(None)
    }

    /// Mutates: whatever was waiting is dropped.
    pub fn put(&mut self, value: T) {
        self.0 = Some(value);
    }

    /// Mutates: takes the value out, leaving nothing.
    pub fn take(&mut self) -> Option<T> {
        self.0.take()
    }
}
