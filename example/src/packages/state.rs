//! What a screen keeps between two button presses.

use std::sync::{Mutex, MutexGuard, PoisonError};

pub(super) struct Held<T>(Mutex<Option<T>>);

impl<T> Held<T> {
    pub(super) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Option<T>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads the value without waiting: a render must not block on a call that
    /// holds it, and the call's end renders again.
    pub(super) fn peek<R>(&self, read: impl FnOnce(&T) -> Option<R>) -> Option<R> {
        self.0.try_lock().ok()?.as_ref().and_then(read)
    }

    /// Runs `use_it` on the value `create` made earlier.
    pub(super) fn with<R>(
        &self,
        use_it: impl FnOnce(&mut T) -> Result<R, String>,
    ) -> Result<R, String> {
        match self.lock().as_mut() {
            Some(value) => use_it(value),
            None => Err("create it first".into()),
        }
    }
}
