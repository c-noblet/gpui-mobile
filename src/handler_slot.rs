//! Calling into a value kept in a `RefCell` slot without holding the borrow.

use std::cell::RefCell;

/// Take the value out of `slot` for the duration of `call`, so that `call` may
/// read or replace the slot. The value goes back unless a new one was set.
pub(crate) fn with_taken<T, R>(
    slot: &RefCell<Option<T>>,
    call: impl FnOnce(&mut T) -> R,
) -> Option<R> {
    let mut value = slot.borrow_mut().take()?;
    let result = call(&mut value);
    slot.borrow_mut().get_or_insert(value);
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slot_is_free_during_the_call_and_refilled_after() {
        let slot = RefCell::new(Some(1));

        let seen = with_taken(&slot, |value| (*value, slot.borrow_mut().take()));

        assert_eq!(seen, Some((1, None)));
        assert_eq!(*slot.borrow(), Some(1));
    }

    #[test]
    fn a_value_set_during_the_call_is_kept() {
        let slot = RefCell::new(Some(1));

        with_taken(&slot, |_| *slot.borrow_mut() = Some(2));

        assert_eq!(*slot.borrow(), Some(2));
    }

    #[test]
    fn an_empty_slot_skips_the_call() {
        let slot = RefCell::new(None::<i32>);

        assert_eq!(with_taken(&slot, |_| ()), None);
    }
}
