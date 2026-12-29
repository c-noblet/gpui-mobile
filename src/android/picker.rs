//! The file prompt's rules, apart from JNI so that they are tested on the host.

/// The one file prompt that may be open, with what answers it.
pub(super) struct Slot<T> {
    last_id: u64,
    pending: Option<(u64, bool, T)>,
}

impl<T> Slot<T> {
    pub(super) const fn new() -> Self {
        Self {
            last_id: 0,
            pending: None,
        }
    }

    /// Takes the slot and returns the prompt's id, or gives `answer` back when a
    /// prompt is already open.
    pub(super) fn open(&mut self, multiple: bool, answer: T) -> Result<u64, T> {
        if self.pending.is_some() {
            return Err(answer);
        }
        self.last_id = self.last_id.wrapping_add(1);
        self.pending = Some((self.last_id, multiple, answer));
        Ok(self.last_id)
    }

    /// Whether prompt `id` takes several files; `None` when it is over.
    pub(super) fn multiple(&self, id: u64) -> Option<bool> {
        self.pending
            .as_ref()
            .filter(|pending| pending.0 == id)
            .map(|pending| pending.1)
    }

    /// Ends prompt `id` and hands out its answer, once. A late call from the
    /// Activity of an earlier prompt gets nothing.
    pub(super) fn take(&mut self, id: u64) -> Option<T> {
        self.multiple(id)?;
        self.pending.take().map(|pending| pending.2)
    }
}

/// The file name to import a document under: the provider's display name, which keeps
/// the extension and Unicode, or else the URI's last segment. It never leaves the
/// import directory.
pub(super) fn import_name(display: Option<String>, last_segment: Option<String>) -> String {
    const FALLBACK: &str = "attachment";
    let name = display
        .filter(|name| !name.is_empty())
        .or(last_segment)
        .unwrap_or_default()
        .replace(['/', '\\', '\0'], "_");
    match name.as_str() {
        "" | "." | ".." => FALLBACK.into(),
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::{Slot, import_name};

    #[test]
    fn one_prompt_at_a_time_answered_once() {
        let mut slot = Slot::new();
        let first = slot.open(true, "first").unwrap();
        assert_eq!(slot.open(false, "second"), Err("second"));
        assert_eq!(slot.multiple(first), Some(true));
        assert_eq!(slot.take(first), Some("first"));
        assert_eq!(slot.take(first), None);
    }

    #[test]
    fn a_late_activity_does_not_answer_the_next_prompt() {
        let mut slot = Slot::new();
        let first = slot.open(false, 1).unwrap();
        slot.take(first);
        let second = slot.open(false, 2).unwrap();
        assert_eq!(slot.take(first), None);
        assert_eq!(slot.multiple(second), Some(false));
    }

    #[test]
    fn an_imported_name_stays_in_its_directory() {
        let name = |display: Option<&str>, last: Option<&str>| {
            import_name(display.map(Into::into), last.map(Into::into))
        };
        assert_eq!(name(Some("été.pdf"), Some("12")), "été.pdf");
        assert_eq!(name(Some("../a\\b\0"), None), ".._a_b_");
        assert_eq!(name(Some(""), Some("msf:12")), "msf:12");
        assert_eq!(name(None, None), "attachment");
        assert_eq!(name(Some(".."), Some("x")), "attachment");
        assert_eq!(name(Some("."), None), "attachment");
    }
}
