//! The saves in flight, as files of the app, so that one outlives its process. Plain
//! files and rules, apart from JNI so that they are tested on the host.
//!
//! ```text
//! <token>.data    the bytes to write (none for `get_save_path`)
//! <token>.record  the suggested name, and how far the save got:
//!                 Waiting -> Chosen -> Writing
//! <token>.done    the outcome of a recovered save, until the app takes it
//! ```

use super::{RecoveredSave, SavedFile};
use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

/// A picker left open longer than this is taken for gone.
const MAX_AGE: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// How far a save got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum State {
    /// The picker is open.
    Waiting,
    /// The user chose a document; nothing is written yet.
    Chosen { address: String },
    /// Writing began. `was_empty` says whether the document held no byte before.
    Writing { address: String, was_empty: bool },
}

/// One save in flight.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Record {
    pub(super) name: String,
    pub(super) state: State,
}

/// What a request Activity restored for a save has to do.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Restore {
    /// Android still delivers the picker's result to it.
    Wait,
    /// The result is in: write the bytes.
    Resume,
    /// Nothing is left for it to do.
    Finish,
}

/// `live` says whether this process already works on the save.
pub(super) fn on_restore(state: Option<&State>, live: bool) -> Restore {
    match state {
        Some(State::Waiting) => Restore::Wait,
        Some(State::Chosen { .. } | State::Writing { .. }) if !live => Restore::Resume,
        Some(State::Chosen { .. } | State::Writing { .. }) | None => Restore::Finish,
    }
}

fn file(directory: &Path, token: &str, kind: &str) -> PathBuf {
    directory.join(format!("{token}.{kind}"))
}

/// Where the bytes of save `token` are.
pub(super) fn data(directory: &Path, token: &str) -> PathBuf {
    file(directory, token, "data")
}

/// Writes `bytes` whole, or leaves the earlier file.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let partial = path.with_extension("tmp");
    let written = std::fs::File::create(&partial).and_then(|mut out| {
        out.write_all(bytes)?;
        out.sync_all()?;
        std::fs::rename(&partial, path)
    });
    if written.is_err() {
        // The error that matters is the one of the write.
        let _ = std::fs::remove_file(&partial);
    }
    written
}

/// Stores a new save and returns its token. The bytes are on disk on return.
pub(super) fn create(directory: &Path, name: &str, bytes: Option<&[u8]>) -> io::Result<String> {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let stamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    let token = format!("{stamp:x}-{}", COUNT.fetch_add(1, Ordering::Relaxed));
    std::fs::create_dir_all(directory)?;
    let record = Record {
        name: name.into(),
        state: State::Waiting,
    };
    let stored = bytes
        .map_or(Ok(()), |bytes| replace(&data(directory, &token), bytes))
        .and_then(|()| write(directory, &token, &record));
    if stored.is_err() {
        remove(directory, &token);
    }
    stored.map(|()| token)
}

/// Stores how far save `token` got.
pub(super) fn write(directory: &Path, token: &str, record: &Record) -> io::Result<()> {
    let name = record.name.replace('\0', " ");
    let text = match &record.state {
        State::Waiting => name,
        State::Chosen { address } => format!("{name}\0{address}"),
        State::Writing { address, was_empty } => {
            let held = if *was_empty { "empty" } else { "held" };
            format!("{name}\0{address}\0{held}")
        }
    };
    replace(&file(directory, token, "record"), text.as_bytes())
}

fn read_text(path: &Path) -> io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The record of save `token`; `None` once it is over.
pub(super) fn read(directory: &Path, token: &str) -> io::Result<Option<Record>> {
    let Some(text) = read_text(&file(directory, token, "record"))? else {
        return Ok(None);
    };
    let mut fields = text.split('\0');
    let name = fields.next().unwrap_or_default().to_string();
    let address = fields.next().map(str::to_string);
    let state = match (address, fields.next()) {
        (None, _) => State::Waiting,
        (Some(address), None) => State::Chosen { address },
        (Some(address), Some(held)) => State::Writing {
            address,
            was_empty: held == "empty",
        },
    };
    Ok(Some(Record { name, state }))
}

/// Forgets save `token`. A file that cannot be removed now is left to [`clean`].
pub(super) fn remove(directory: &Path, token: &str) {
    for kind in ["record", "data"] {
        if let Err(error) = std::fs::remove_file(file(directory, token, kind)) {
            if error.kind() != io::ErrorKind::NotFound {
                log::warn!("could not remove a pending save: {error}");
            }
        }
    }
}

/// Keeps the outcome of a recovered save for [`take_reports`].
pub(super) fn report(directory: &Path, token: &str, save: &RecoveredSave) -> io::Result<()> {
    let name = save.suggested_name.replace('\0', " ");
    let text = match &save.outcome {
        Ok(saved) => format!("ok\0{name}\0{}\0{}", saved.name, saved.address),
        Err(error) => format!("error\0{name}\0{error}"),
    };
    replace(&file(directory, token, "done"), text.as_bytes())
}

fn parse_report(text: &str) -> Option<RecoveredSave> {
    let fields: Vec<&str> = text.split('\0').collect();
    let (suggested_name, outcome) = match fields.as_slice() {
        ["ok", suggested, name, address] => (
            suggested,
            Ok(SavedFile {
                name: (*name).into(),
                address: (*address).into(),
            }),
        ),
        ["error", suggested, error] => (suggested, Err((*error).into())),
        _ => return None,
    };
    Some(RecoveredSave {
        suggested_name: (*suggested_name).into(),
        outcome,
    })
}

fn files(directory: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<_>>>()?;
    files.sort();
    Ok(files)
}

/// The outcomes not yet taken; each is given once.
pub(super) fn take_reports(directory: &Path) -> io::Result<Vec<RecoveredSave>> {
    let mut reports = Vec::new();
    for path in files(directory)? {
        if path.extension().is_none_or(|kind| kind != "done") {
            continue;
        }
        let Some(text) = read_text(&path)? else {
            continue;
        };
        std::fs::remove_file(&path)?;
        reports.extend(parse_report(&text));
    }
    Ok(reports)
}

/// Removes what dead requests left. Android forgets its Activities at a restart of the
/// phone, so a file from before it, or older than [`MAX_AGE`], has no request left.
/// The saves in `live` are in use.
pub(super) fn clean(
    directory: &Path,
    now: SystemTime,
    since_boot: Duration,
    live: &BTreeSet<String>,
) -> io::Result<()> {
    for path in files(directory)? {
        let token = path.file_stem().and_then(|stem| stem.to_str());
        let report = path.extension().is_some_and(|kind| kind == "done");
        if report || token.is_none_or(|token| live.contains(token)) {
            continue;
        }
        let modified = std::fs::metadata(&path)?.modified()?;
        let age = now.duration_since(modified).unwrap_or_default();
        if age > since_boot.min(MAX_AGE) {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "pending_tests.rs"]
mod tests;
