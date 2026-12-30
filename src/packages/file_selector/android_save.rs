//! Saving bytes where the user chooses, also when the process dies under the picker.
//! What is on disk and what each state asks for is in `pending.rs`.

use super::super::pending::{self, Record, Restore, State};
use super::super::{RecoveredSave, SaveFileOptions, SavedFile};
use super::{CREATE, OPENABLE, mime_types};
use crate::android::java::{self, JavaResult};
use crate::android::picking::{Picked, pick_tagged};
use crate::android::{import, jni as jni_helpers, request};
use jni::Env;
use jni::objects::{JByteArray, JObject, JValue};
use jni::refs::Global;
use parking_lot::Mutex;
use std::collections::BTreeSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The saves this process works on.
static LIVE: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

const UNTITLED: &str = "untitled";

/// A save of this call, forgotten when the call ends, however it ends.
pub(super) struct Entry {
    directory: PathBuf,
    token: String,
}

impl Drop for Entry {
    fn drop(&mut self) {
        pending::remove(&self.directory, &self.token);
        LIVE.lock().remove(&self.token);
    }
}

fn directory(env: &mut Env<'_>, context: &JObject<'_>) -> JavaResult<PathBuf> {
    let files = env
        .call_method(
            context,
            jni::jni_str!("getNoBackupFilesDir"),
            jni::jni_sig!("()Ljava/io/File;"),
            &[],
        )?
        .l()?;
    let files = import::string_of(env, &files, jni::jni_str!("getAbsolutePath"))?
        .ok_or("the app has no files directory")?;
    Ok(Path::new(&files).join("gpui-saves"))
}

fn since_boot() -> Duration {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: the call writes one `timespec`, which `time` is.
    let read = unsafe { libc::clock_gettime(libc::CLOCK_BOOTTIME, &mut time) };
    match u64::try_from(time.tv_sec) {
        Ok(seconds) if read == 0 => Duration::from_secs(seconds),
        // Unknown: only the age limit of the cleaning applies.
        _ => Duration::MAX,
    }
}

/// The directory of the pending saves, rid of what dead requests left.
fn cleaned_directory() -> Result<PathBuf, String> {
    let directory = java::call(directory)?;
    let live = LIVE.lock();
    if let Err(error) = pending::clean(&directory, SystemTime::now(), since_boot(), &live) {
        log::warn!("could not clean the pending saves: {error}");
    }
    Ok(directory)
}

/// Stores the save, then opens the picker and waits.
pub(super) fn ask(
    options: &SaveFileOptions,
    bytes: Option<&[u8]>,
) -> Result<(Entry, Option<Picked>), String> {
    request::refuse_blocking()?;
    let mime = mime_types(&options.accept_type_groups)
        .into_iter()
        .next()
        .unwrap_or_else(|| "*/*".into());
    let name = options
        .suggested_name
        .clone()
        .unwrap_or_else(|| UNTITLED.into());
    let directory = cleaned_directory()?;
    let token = pending::create(&directory, &name, bytes)
        .map_err(|error| format!("Could not keep the bytes to save: {error}"))?;
    LIVE.lock().insert(token.clone());
    let entry = Entry { directory, token };
    let picked = pick_tagged(&entry.token, move |env| {
        let intent = java::new_intent(env, CREATE)?;
        java::add_category(env, &intent, OPENABLE)?;
        java::set_type(env, &intent, &mime)?;
        java::put_string(env, &intent, "android.intent.extra.TITLE", &name)?;
        Ok(intent)
    })?;
    Ok((entry, picked))
}

pub(crate) fn save_file(
    options: &SaveFileOptions,
    bytes: &[u8],
) -> Result<Option<SavedFile>, String> {
    let (entry, picked) = ask(options, Some(bytes))?;
    let Some(picked) = picked else {
        return Ok(None);
    };
    java::call(|env, _| {
        Ok(export(
            env,
            picked.activity(),
            &entry.directory,
            &entry.token,
        ))
    })?
    .map(Some)
}

pub(crate) fn take_recovered_saves() -> Result<Vec<RecoveredSave>, String> {
    let directory = cleaned_directory()?;
    pending::take_reports(&directory)
        .map_err(|error| format!("Could not read the recovered saves: {error}"))
}

fn record(directory: &Path, token: &str) -> Result<Option<Record>, String> {
    pending::read(directory, token).map_err(|error| format!("Could not read a save: {error}"))
}

fn parse<'local>(env: &mut Env<'local>, address: &str) -> JavaResult<JObject<'local>> {
    let address = env.new_string(address)?;
    Ok(env
        .call_static_method(
            jni::jni_str!("android/net/Uri"),
            jni::jni_str!("parse"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
            &[JValue::Object(&address)],
        )?
        .l()?)
}

/// Writes the bytes of save `token` to the document recorded for it.
fn export(
    env: &mut Env<'_>,
    context: &JObject<'_>,
    directory: &Path,
    token: &str,
) -> Result<SavedFile, String> {
    let record = record(directory, token)?.ok_or("the save is over")?;
    java::in_frame(env, |env| {
        let resolver = import::resolver(env, context)?;
        Ok(write_document(env, &resolver, directory, token, record))
    })?
}

fn write_document(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    directory: &Path,
    token: &str,
    mut record: Record,
) -> Result<SavedFile, String> {
    let (address, known) = match record.state {
        State::Waiting => return Err("no document was chosen".into()),
        State::Chosen { address } => (address, None),
        State::Writing { address, was_empty } => (address, Some(was_empty)),
    };
    let uri = java::in_frame(env, |env| {
        let uri = parse(env, &address)?;
        Ok(env.new_global_ref(&uri)?)
    })?;
    // A document whose size is unknown counts as one that held bytes.
    let was_empty = known.unwrap_or_else(|| {
        java::in_frame(env, |env| import::declared_size(env, resolver, &uri))
            .is_ok_and(|size| size == Some(0))
    });
    record.state = State::Writing {
        address: address.clone(),
        was_empty,
    };
    let written = pending::write(directory, token, &record)
        .map_err(|error| format!("Could not record the save: {error}"))
        .and_then(|()| {
            let data = pending::data(directory, token);
            java::in_frame(env, |env| copy_to(env, resolver, &uri, &data))
        });
    if let Err(error) = written {
        return Err(match was_empty {
            true => discard(env, resolver, &uri, error),
            false => error,
        });
    }
    let name = java::in_frame(env, |env| import::display_name(env, resolver, &uri))
        .ok()
        .flatten()
        .unwrap_or(record.name);
    Ok(SavedFile { name, address })
}

/// Truncates the document and writes the file `data` into it.
fn copy_to(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    uri: &JObject<'_>,
    data: &Path,
) -> JavaResult<()> {
    let mut data = std::fs::File::open(data).map_err(|error| {
        // `get_save_path` keeps none: its caller was to write them.
        if error.kind() == std::io::ErrorKind::NotFound {
            "the app was closed before it wrote the file".into()
        } else {
            format!("the bytes to save cannot be read: {error}")
        }
    })?;
    let mode = env.new_string("wt")?;
    let output = env
        .call_method(
            resolver,
            jni::jni_str!("openOutputStream"),
            jni::jni_sig!("(Landroid/net/Uri;Ljava/lang/String;)Ljava/io/OutputStream;"),
            &[JValue::Object(uri), JValue::Object(&mode)],
        )?
        .l()?;
    if output.is_null() {
        return Err("the document cannot be written".into());
    }
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        let read = data.read(&mut chunk).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        let bytes = chunk.get(..read).ok_or("read past the buffer")?;
        java::in_frame(env, |env| {
            let array: JByteArray<'_> = env.byte_array_from_slice(bytes)?;
            env.call_method(
                &output,
                jni::jni_str!("write"),
                jni::jni_sig!("([B)V"),
                &[JValue::Object(&array)],
            )?;
            Ok(())
        })?;
    }
    // A provider reports a failed upload here.
    env.call_method(&output, jni::jni_str!("close"), jni::jni_sig!("()V"), &[])?;
    Ok(())
}

/// Deletes the document the failed save created, and returns the error to report.
fn discard(env: &mut Env<'_>, resolver: &JObject<'_>, uri: &JObject<'_>, error: String) -> String {
    let deleted = java::in_frame(env, |env| {
        Ok(env
            .call_static_method(
                jni::jni_str!("android/provider/DocumentsContract"),
                jni::jni_str!("deleteDocument"),
                jni::jni_sig!("(Landroid/content/ContentResolver;Landroid/net/Uri;)Z"),
                &[JValue::Object(resolver), JValue::Object(uri)],
            )?
            .z()?)
    });
    match deleted {
        Ok(true) => error,
        Ok(false) => format!("{error}; the empty document could not be deleted"),
        Err(why) => format!("{error}; the empty document could not be deleted: {why}"),
    }
}

/// Records the document the user chose, before anything can lose the result.
pub(crate) fn chosen(
    env: &mut Env<'_>,
    screen: &JObject<'_>,
    token: &str,
    data: &JObject<'_>,
) -> JavaResult<()> {
    let uri = env
        .call_method(
            data,
            jni::jni_str!("getData"),
            jni::jni_sig!("()Landroid/net/Uri;"),
            &[],
        )?
        .l()?;
    if uri.is_null() {
        return Ok(());
    }
    let address = import::string_of(env, &uri, jni::jni_str!("toString"))?
        .ok_or("the chosen document has no address")?;
    let directory = directory(env, screen)?;
    if let Some(mut record) = record(&directory, token)? {
        record.state = State::Chosen { address };
        pending::write(&directory, token, &record).map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// Takes over a request Activity of an earlier process: `true` keeps it.
pub(crate) fn restored(env: &mut Env<'_>, screen: &JObject<'_>, token: &str) -> JavaResult<bool> {
    let directory = directory(env, screen)?;
    let record = record(&directory, token)?;
    let live = LIVE.lock().contains(token);
    match pending::on_restore(record.as_ref().map(|record| &record.state), live) {
        Restore::Wait => Ok(true),
        Restore::Finish => Ok(false),
        Restore::Resume => {
            finish_later(env, screen, directory, token)?;
            Ok(true)
        }
    }
}

/// The picker's result for a save whose caller is gone: `true` keeps the Activity.
pub(crate) fn recover(env: &mut Env<'_>, screen: &JObject<'_>, token: &str) -> JavaResult<bool> {
    let directory = directory(env, screen)?;
    match record(&directory, token)?.map(|record| record.state) {
        Some(State::Chosen { .. }) if !LIVE.lock().contains(token) => {
            finish_later(env, screen, directory, token)?;
            Ok(true)
        }
        // A writer is at work and finishes the Activity it holds.
        Some(State::Chosen { .. } | State::Writing { .. }) => Ok(false),
        // Cancelled.
        Some(State::Waiting) | None => {
            pending::remove(&directory, token);
            Ok(false)
        }
    }
}

/// A request Activity of an earlier process went away with no result.
pub(crate) fn abandoned(env: &mut Env<'_>, screen: &JObject<'_>, token: &str) -> JavaResult<()> {
    let directory = directory(env, screen)?;
    if record(&directory, token)?.is_some_and(|record| record.state == State::Waiting) {
        pending::remove(&directory, token);
    }
    Ok(())
}

/// Writes away from the UI thread, keeps the outcome for the app and finishes `screen`,
/// which holds the grant until then.
fn finish_later(
    env: &mut Env<'_>,
    screen: &JObject<'_>,
    directory: PathBuf,
    token: &str,
) -> JavaResult<()> {
    let screen: Global<JObject<'static>> = env.new_global_ref(screen)?;
    let screen = request::Screen::new(screen);
    let token = token.to_string();
    LIVE.lock().insert(token.clone());
    std::thread::Builder::new()
        .name("gpui-file-save".into())
        .spawn(move || {
            let kept = jni_helpers::with_env(|thread_env| {
                let suggested_name = record(&directory, &token)?.ok_or("the save is over")?.name;
                let outcome = export(thread_env, screen.activity(), &directory, &token);
                let save = RecoveredSave {
                    suggested_name,
                    outcome,
                };
                pending::report(&directory, &token, &save).map_err(|error| error.to_string())
            });
            if let Err(error) = kept {
                log::error!("recovered save: {error}");
            }
            pending::remove(&directory, &token);
            LIVE.lock().remove(&token);
            drop(screen);
        })
        .map_err(|error| error.to_string())?;
    Ok(())
}
