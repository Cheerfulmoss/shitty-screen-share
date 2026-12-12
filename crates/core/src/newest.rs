//! A place that holds only the newest thing put in it (rows F1, F2).

/// Holds at most one value. Putting a second replaces the first, so a slow
/// reader gets the newest and the older ones are dropped, never queued.
#[derive(Debug)]
pub struct Newest<T>(Option<T>);

impl<T> Default for Newest<T> {
    fn default() -> Newest<T> {
        Newest::empty()
    }
}

impl<T> Newest<T> {
    pub const fn empty() -> Newest<T> {
        Newest(None)
    }

    /// Mutates: whatever was waiting is dropped. Says whether the place
    /// was empty before.
    pub fn put(&mut self, value: T) -> bool {
        self.0.replace(value).is_none()
    }

    /// Mutates: takes the value out, leaving nothing.
    pub fn take(&mut self) -> Option<T> {
        self.0.take()
    }
}
