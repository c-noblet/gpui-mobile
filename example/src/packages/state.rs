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
