//! The rules of a request made through an Activity and of the file prompt, apart from
//! JNI so that they are tested on the host.

/// Why documents could not be copied into the app.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ImportError {
    /// The document called `name` holds more than the limit.
    TooLarge { name: String, max_bytes: u64 },
    /// Anything else.
    Other(String),
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge { name, max_bytes } => {
                write!(f, "{name} is larger than the limit of {max_bytes} bytes")
            }
            Self::Other(message) => f.write_str(message),
        }
    }
}

impl From<String> for ImportError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

/// Whether a declared size is over the limit. A size may be missing or wrong, so
/// [`copy_limited`] holds the limit too.
pub(super) fn exceeds(size: Option<u64>, max_bytes: Option<u64>) -> bool {
    size.zip(max_bytes).is_some_and(|(size, max)| size > max)
}

/// Copies `source` into `sink` unless it holds more than `max_bytes`: `Ok(false)`
/// then, with at most `max_bytes` written.
pub(super) fn copy_limited(
    source: &mut impl std::io::Read,
    sink: &mut impl std::io::Write,
    max_bytes: Option<u64>,
) -> std::io::Result<bool> {
    let mut chunk = vec![0u8; 64 * 1024];
    let mut left = max_bytes.unwrap_or(u64::MAX);
    loop {
        let read = source.read(&mut chunk)?;
        if read == 0 {
            return Ok(true);
        }
        let Some(rest) = left.checked_sub(read as u64) else {
            return Ok(false);
        };
        left = rest;
        let bytes = chunk
            .get(..read)
            .ok_or_else(|| std::io::Error::other("read past the buffer"))?;
        sink.write_all(bytes)?;
    }
}

/// The one request that may be open, with what answers it.
pub(super) struct Slot<T> {
    last_id: u64,
    pending: Option<(u64, T)>,
}

impl<T> Slot<T> {
    pub(super) const fn new() -> Self {
        Self {
            last_id: 0,
            pending: None,
        }
    }

    /// Takes the slot and returns the request's id, or gives `answer` back when a
    /// request is already open.
    /// `now` keeps the ids of a new process apart from those of an earlier one, whose
    /// Activities Android may still restore.
    pub(super) fn open(&mut self, answer: T, now: u64) -> Result<u64, T> {
        if self.pending.is_some() {
            return Err(answer);
        }
        self.last_id = self.last_id.max(now).wrapping_add(1);
        self.pending = Some((self.last_id, answer));
        Ok(self.last_id)
    }

    /// The answer of request `id`; `None` when it is over.
    pub(super) fn get_mut(&mut self, id: u64) -> Option<&mut T> {
        self.pending
            .as_mut()
            .filter(|pending| pending.0 == id)
            .map(|pending| &mut pending.1)
    }

    /// Ends request `id` and hands out its answer, once. A late call from the
    /// Activity of an earlier request gets nothing.
    pub(super) fn take(&mut self, id: u64) -> Option<T> {
        self.get_mut(id)?;
        self.pending.take().map(|pending| pending.1)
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
    use super::{ImportError, Slot, copy_limited, exceeds, import_name};

    #[test]
    fn one_request_at_a_time_answered_once() {
        let mut slot = Slot::new();
        let first = slot.open("first", 0).unwrap();
        assert_eq!(slot.open("second", 0), Err("second"));
        assert_eq!(slot.get_mut(first), Some(&mut "first"));
        assert_eq!(slot.take(first), Some("first"));
        assert_eq!(slot.take(first), None);
    }

    #[test]
    fn a_late_activity_does_not_answer_the_next_request() {
        let mut slot = Slot::new();
        let first = slot.open(1, 0).unwrap();
        slot.take(first);
        let second = slot.open(2, 0).unwrap();
        assert_eq!(slot.take(first), None);
        assert_eq!(slot.get_mut(second), Some(&mut 2));
    }

    #[test]
    fn a_new_process_does_not_reuse_an_id() {
        let earlier = Slot::new().open((), 100).unwrap();
        let later = Slot::new().open((), 200).unwrap();
        assert_ne!(earlier, later);
    }

    #[test]
    fn a_copy_stops_at_the_limit_whatever_size_was_declared() {
        // Declared as 3 bytes, the source holds 200,000.
        let (declared, limit) = (Some(3), Some(100_000));
        assert!(!exceeds(declared, limit));
        let mut sink = Vec::new();
        let source = vec![7u8; 200_000];
        assert!(!copy_limited(&mut source.as_slice(), &mut sink, limit).unwrap());
        assert!(sink.len() <= 100_000);
    }

    #[test]
    fn the_limit_itself_is_allowed() {
        let mut sink = Vec::new();
        assert!(copy_limited(&mut [1u8; 4].as_slice(), &mut sink, Some(4)).unwrap());
        assert_eq!(sink, [1; 4]);
        assert!(!copy_limited(&mut [1u8; 5].as_slice(), &mut sink, Some(4)).unwrap());
        assert!(!exceeds(Some(4), Some(4)));
        assert!(exceeds(Some(5), Some(4)));
        assert!(!exceeds(None, Some(0)));
        assert!(!exceeds(Some(u64::MAX), None));
    }

    #[test]
    fn a_document_too_large_is_named_with_the_limit() {
        let error = ImportError::TooLarge {
            name: "a.bin".into(),
            max_bytes: 4,
        };
        assert_eq!(
            error.to_string(),
            "a.bin is larger than the limit of 4 bytes"
        );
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
