// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Android Storage Access Framework bridge returning readable local files.
//!
//! `GpuiPathPicker` is the Activity Android needs to receive the result; all it is
//! asked and answers passes through the three exports below, on the UI thread.
//! Nothing waits on GPUI's event thread: that would deadlock Android's
//! pause/resume handshakes.

use super::jni::{self as jni_helpers, JniExt};
use super::picker::{Slot, import_name};
use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use gpui::PathPromptOptions;
use jni::Env;
use jni::objects::{JByteArray, JObject, JValue};
use jni::refs::Global;
use parking_lot::Mutex;
use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};

const PICK_FILES: i32 = 9010;
/// `Activity.RESULT_OK`.
const RESULT_OK: i32 = -1;
/// `Intent.FLAG_GRANT_READ_URI_PERMISSION`.
const GRANT_READ: i32 = 1;
const REQUEST_EXTRA: &str = "io.github.c_noblet.gpui_pocket.REQUEST";

type Picked = Result<Option<Vec<PathBuf>>>;

static PENDING: Mutex<Slot<oneshot::Sender<Picked>>> = Mutex::new(Slot::new());

pub(super) fn prompt(options: PathPromptOptions) -> oneshot::Receiver<Picked> {
    let (sender, receiver) = oneshot::channel();
    if !options.files || options.directories {
        let _ = sender.send(Err(anyhow!(
            "Android file prompts support files only; directory URIs are not filesystem paths"
        )));
        return receiver;
    }
    let opened = PENDING.lock().open(options.multiple, sender);
    match opened {
        Err(unopened) => {
            let _ = unopened.send(Err(anyhow!("A file picker is already open")));
        }
        Ok(id) => {
            if let Err(error) = jni_helpers::with_env(|env| start_picker(env, id)) {
                complete(id, Err(anyhow!(error)));
            }
        }
    }
    receiver
}

fn complete(id: u64, picked: Picked) {
    let sender = PENDING.lock().take(id);
    if let Some(sender) = sender {
        let _ = sender.send(picked);
    }
}

/// Clears a pending Java exception, so that the thread can go on calling Java.
fn checked<T>(env: &mut Env<'_>, result: jni::errors::Result<T>) -> Result<T, String> {
    result.map_err(|error| {
        env.exception_clear();
        error.to_string()
    })
}

#[expect(clippy::cast_possible_wrap, reason = "ids count prompts from 1")]
fn start_picker(env: &mut Env<'_>, id: u64) -> Result<(), String> {
    let activity = jni_helpers::activity(env)?;
    let class = jni_helpers::find_app_class(env, "io.github.c_noblet.gpui_pocket.GpuiPathPicker")?;
    let intent = env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Landroid/content/Context;Ljava/lang/Class;)V"),
        &[JValue::Object(&activity), JValue::Object(&class)],
    );
    let intent = checked(env, intent)?;
    let key = env.new_string(REQUEST_EXTRA).e()?;
    let put = env.call_method(
        &intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;J)Landroid/content/Intent;"),
        &[JValue::Object(&key), JValue::Long(id as i64)],
    );
    checked(env, put)?;
    let started = env.call_method(
        &activity,
        jni::jni_str!("startActivity"),
        jni::jni_sig!("(Landroid/content/Intent;)V"),
        &[JValue::Object(&intent)],
    );
    checked(env, started)?;
    Ok(())
}

/// The id of the prompt a `GpuiPathPicker` was started for.
#[expect(
    clippy::cast_sign_loss,
    reason = "the extra holds an id put by start_picker"
)]
fn request_id(env: &mut Env<'_>, picker: &JObject<'_>) -> Result<u64, String> {
    let intent = env.call_method(
        picker,
        jni::jni_str!("getIntent"),
        jni::jni_sig!("()Landroid/content/Intent;"),
        &[],
    );
    let intent = checked(env, intent)?.l().e()?;
    let key = env.new_string(REQUEST_EXTRA).e()?;
    let id = env.call_method(
        &intent,
        jni::jni_str!("getLongExtra"),
        jni::jni_sig!("(Ljava/lang/String;J)J"),
        &[JValue::Object(&key), JValue::Long(0)],
    );
    Ok(checked(env, id)?.j().e()? as u64)
}

fn finish(env: &mut Env<'_>, picker: &JObject<'_>) -> Result<(), String> {
    let finished = env.call_method(picker, jni::jni_str!("finish"), jni::jni_sig!("()V"), &[]);
    checked(env, finished).map(|_| ())
}

/// Opens the system's document picker from the new `GpuiPathPicker`.
fn launch(env: &mut Env<'_>, picker: &JObject<'_>, multiple: bool) -> Result<(), String> {
    let action = env.new_string("android.intent.action.OPEN_DOCUMENT").e()?;
    let intent = env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&action)],
    );
    let intent = checked(env, intent)?;
    let category = env.new_string("android.intent.category.OPENABLE").e()?;
    let added = env.call_method(
        &intent,
        jni::jni_str!("addCategory"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&category)],
    );
    checked(env, added)?;
    let any = env.new_string("*/*").e()?;
    let typed = env.call_method(
        &intent,
        jni::jni_str!("setType"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&any)],
    );
    checked(env, typed)?;
    let extra = env.new_string("android.intent.extra.ALLOW_MULTIPLE").e()?;
    let put = env.call_method(
        &intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;Z)Landroid/content/Intent;"),
        &[JValue::Object(&extra), JValue::Bool(multiple)],
    );
    checked(env, put)?;
    let flagged = env.call_method(
        &intent,
        jni::jni_str!("addFlags"),
        jni::jni_sig!("(I)Landroid/content/Intent;"),
        &[JValue::Int(GRANT_READ)],
    );
    checked(env, flagged)?;
    let started = env.call_method(
        picker,
        jni::jni_str!("startActivityForResult"),
        jni::jni_sig!("(Landroid/content/Intent;I)V"),
        &[JValue::Object(&intent), JValue::Int(PICK_FILES)],
    );
    checked(env, started)?;
    Ok(())
}

/// `getUri()` of every item of the result, or else its one `getData()`.
fn picked_uris(
    env: &mut Env<'_>,
    data: &JObject<'_>,
) -> Result<Vec<Global<JObject<'static>>>, String> {
    let mut uris = Vec::new();
    let clip = env.call_method(
        data,
        jni::jni_str!("getClipData"),
        jni::jni_sig!("()Landroid/content/ClipData;"),
        &[],
    );
    let clip = checked(env, clip)?.l().e()?;
    if clip.is_null() {
        let uri = env.call_method(
            data,
            jni::jni_str!("getData"),
            jni::jni_sig!("()Landroid/net/Uri;"),
            &[],
        );
        let uri = checked(env, uri)?.l().e()?;
        if !uri.is_null() {
            uris.push(env.new_global_ref(&uri).e()?);
        }
        return Ok(uris);
    }
    let count = env.call_method(
        &clip,
        jni::jni_str!("getItemCount"),
        jni::jni_sig!("()I"),
        &[],
    );
    for index in 0..checked(env, count)?.i().e()? {
        let item = env.call_method(
            &clip,
            jni::jni_str!("getItemAt"),
            jni::jni_sig!("(I)Landroid/content/ClipData$Item;"),
            &[JValue::Int(index)],
        );
        let item = checked(env, item)?.l().e()?;
        let uri = env.call_method(
            &item,
            jni::jni_str!("getUri"),
            jni::jni_sig!("()Landroid/net/Uri;"),
            &[],
        );
        let uri = checked(env, uri)?.l().e()?;
        if !uri.is_null() {
            uris.push(env.new_global_ref(&uri).e()?);
        }
    }
    Ok(uris)
}

/// Calls a method of `target` that takes nothing and returns a `String`, maybe null.
fn string_of(
    env: &mut Env<'_>,
    target: &JObject<'_>,
    method: &jni::strings::JNIStr,
) -> Result<Option<String>, String> {
    let value = env.call_method(target, method, jni::jni_sig!("()Ljava/lang/String;"), &[]);
    let value = checked(env, value)?.l().e()?;
    Ok((!value.is_null()).then(|| jni_helpers::get_string(env, &value)))
}

fn display_name(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    uri: &JObject<'_>,
) -> Result<Option<String>, String> {
    let column = env.new_string("_display_name").e()?;
    let columns = env.new_object_type_array::<jni::objects::JString>(1, &column);
    let columns = checked(env, columns)?;
    let none = JObject::null();
    let cursor = env.call_method(
        resolver,
        jni::jni_str!("query"),
        jni::jni_sig!(
            "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;"
        ),
        &[
            JValue::Object(uri),
            JValue::Object(&columns),
            JValue::Object(&none),
            JValue::Object(&none),
            JValue::Object(&none),
        ],
    );
    let cursor = checked(env, cursor)?.l().e()?;
    if cursor.is_null() {
        return Ok(None);
    }
    let first = env.call_method(
        &cursor,
        jni::jni_str!("moveToFirst"),
        jni::jni_sig!("()Z"),
        &[],
    );
    let name = if checked(env, first)?.z().e()? {
        let value = env.call_method(
            &cursor,
            jni::jni_str!("getString"),
            jni::jni_sig!("(I)Ljava/lang/String;"),
            &[JValue::Int(0)],
        );
        let value = checked(env, value)?.l().e()?;
        (!value.is_null()).then(|| jni_helpers::get_string(env, &value))
    } else {
        None
    };
    let closed = env.call_method(&cursor, jni::jni_str!("close"), jni::jni_sig!("()V"), &[]);
    checked(env, closed)?;
    Ok(name)
}

/// Copies the Java stream `input` into `file`.
#[expect(clippy::cast_sign_loss, reason = "read returns -1 or a length")]
fn copy_stream(env: &mut Env<'_>, input: &JObject<'_>, file: &Path) -> Result<(), String> {
    const CHUNK: usize = 64 * 1024;
    let mut output = std::fs::File::create(file).map_err(|error| error.to_string())?;
    let array: JByteArray<'_> = env.new_byte_array(CHUNK).e()?;
    let mut bytes = vec![0i8; CHUNK];
    loop {
        let read = env.call_method(
            input,
            jni::jni_str!("read"),
            jni::jni_sig!("([B)I"),
            &[JValue::Object(&array)],
        );
        let read = checked(env, read)?.i().e()?;
        if read < 0 {
            return Ok(());
        }
        let chunk = bytes
            .get_mut(..read as usize)
            .ok_or("read returned more than the buffer holds")?;
        array.get_region(env, 0, chunk).e()?;
        let chunk: Vec<u8> = chunk.iter().map(|byte| byte.cast_unsigned()).collect();
        output
            .write_all(&chunk)
            .map_err(|error| error.to_string())?;
    }
}

/// Copies one document into its own directory of the cache.
fn import(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    uri: &JObject<'_>,
    directory: &Path,
) -> Result<PathBuf, String> {
    let display = display_name(env, resolver, uri)?;
    let last = string_of(env, uri, jni::jni_str!("getLastPathSegment"))?;
    let file = directory.join(import_name(display, last));
    std::fs::create_dir(directory)
        .map_err(|error| format!("Could not create import directory: {error}"))?;
    let input = env.call_method(
        resolver,
        jni::jni_str!("openInputStream"),
        jni::jni_sig!("(Landroid/net/Uri;)Ljava/io/InputStream;"),
        &[JValue::Object(uri)],
    );
    let copied = checked(env, input)
        .and_then(|value| value.l().e())
        .and_then(|input| {
            if input.is_null() {
                return Err("Could not read selected document".into());
            }
            let copied = copy_stream(env, &input, &file);
            let closed = env.call_method(&input, jni::jni_str!("close"), jni::jni_sig!("()V"), &[]);
            checked(env, closed)?;
            copied
        });
    if let Err(error) = copied {
        remove_import(&file);
        return Err(error);
    }
    Ok(file)
}

fn remove_import(file: &Path) {
    let _ = std::fs::remove_file(file);
    if let Some(directory) = file.parent() {
        let _ = std::fs::remove_dir(directory);
    }
}

/// Imports every document, or none.
fn import_all(
    env: &mut Env<'_>,
    picker: &JObject<'_>,
    uris: &[Global<JObject<'static>>],
) -> Result<Vec<PathBuf>, String> {
    let resolver = env.call_method(
        picker,
        jni::jni_str!("getContentResolver"),
        jni::jni_sig!("()Landroid/content/ContentResolver;"),
        &[],
    );
    let resolver = checked(env, resolver)?.l().e()?;
    let cache = env.call_method(
        picker,
        jni::jni_str!("getCacheDir"),
        jni::jni_sig!("()Ljava/io/File;"),
        &[],
    );
    let cache = checked(env, cache)?.l().e()?;
    let cache = string_of(env, &cache, jni::jni_str!("getAbsolutePath"))?
        .ok_or("the app has no cache directory")?;
    // Unique across prompts and processes: an earlier import may still be there.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());

    let mut imported = Vec::new();
    for (index, uri) in uris.iter().enumerate() {
        let directory = Path::new(&cache).join(format!("gpui-import-{stamp:x}-{index}"));
        match import(env, &resolver, uri, &directory) {
            Ok(file) => imported.push(file),
            Err(error) => {
                imported.iter().for_each(|file| remove_import(file));
                return Err(error);
            }
        }
    }
    Ok(imported)
}

/// Reads the documents away from the UI thread, since a remote provider's file can
/// be large. The picker stays alive meanwhile, and its temporary URI grants with it.
fn import_then_finish(
    id: u64,
    picker: Global<JObject<'static>>,
    uris: Vec<Global<JObject<'static>>>,
) {
    let spawned = std::thread::Builder::new()
        .name("gpui-file-import".into())
        .spawn(move || {
            let finished = jni_helpers::with_env(|env| {
                let picked = import_all(env, &picker, &uris)
                    .map(|paths| (!paths.is_empty()).then_some(paths))
                    .map_err(|error| anyhow!(error));
                complete(id, picked);
                // `finish` belongs to the UI thread, which this is not.
                let posted = env.call_method(
                    &picker,
                    jni::jni_str!("gpuiFinish"),
                    jni::jni_sig!("()V"),
                    &[],
                );
                checked(env, posted).map(|_| ())
            });
            if let Err(error) = finished {
                complete(id, Err(anyhow!(error.clone())));
                log::error!("file import: {error}");
            }
        });
    if let Err(error) = spawned {
        complete(id, Err(error.into()));
    }
}

fn on_created(env: &mut Env<'_>, picker: &JObject<'_>, restored: bool) -> Result<(), String> {
    let id = request_id(env, picker)?;
    let multiple = PENDING.lock().multiple(id);
    // After process death the prompt that started this Activity is gone.
    let Some(multiple) = multiple else {
        return finish(env, picker);
    };
    // A recreated Activity still waits for the result of the picker it opened.
    if restored {
        return Ok(());
    }
    if let Err(error) = launch(env, picker, multiple) {
        complete(id, Err(anyhow!(error)));
        finish(env, picker)?;
    }
    Ok(())
}

fn on_result(
    env: &mut Env<'_>,
    picker: &JObject<'_>,
    result: i32,
    data: &JObject<'_>,
) -> Result<(), String> {
    let id = request_id(env, picker)?;
    if PENDING.lock().multiple(id).is_none() {
        return Ok(());
    }
    if result != RESULT_OK || data.is_null() {
        complete(id, Ok(None));
        return finish(env, picker);
    }
    let uris = picked_uris(env, data)?;
    let picker = env.new_global_ref(picker).e()?;
    import_then_finish(id, picker, uris);
    Ok(())
}

/// `GpuiPathPicker.onCreate`.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiPathPicker_nativeCreated(
    _env: *mut c_void,
    picker: *mut c_void,
    restored: bool,
) {
    let handled = jni_helpers::with_env(|env| {
        // SAFETY: JNI hands a live local reference for the length of this call.
        let picker = unsafe { JObject::from_raw(env, picker.cast()) };
        on_created(env, &picker, restored)
    });
    if let Err(error) = handled {
        log::error!("file picker: {error}");
    }
}

/// `GpuiPathPicker.onActivityResult`.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity and a result `Intent` or null.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiPathPicker_nativeResult(
    _env: *mut c_void,
    picker: *mut c_void,
    request: i32,
    result: i32,
    data: *mut c_void,
) {
    if request != PICK_FILES {
        return;
    }
    let handled = jni_helpers::with_env(|env| {
        // SAFETY: JNI hands live local references for the length of this call.
        let picker = unsafe { JObject::from_raw(env, picker.cast()) };
        // SAFETY: as above.
        let data = unsafe { JObject::from_raw(env, data.cast()) };
        let outcome = on_result(env, &picker, result, &data);
        if let Err(error) = &outcome {
            complete(request_id(env, &picker)?, Err(anyhow!(error.clone())));
            finish(env, &picker)?;
        }
        outcome
    });
    if let Err(error) = handled {
        log::error!("file picker: {error}");
    }
}

/// `GpuiPathPicker.onDestroy`, when it is finishing: a prompt nothing answered
/// was cancelled.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiPathPicker_nativeDestroyed(
    _env: *mut c_void,
    picker: *mut c_void,
) {
    let _ = jni_helpers::with_env(|env| {
        // SAFETY: JNI hands a live local reference for the length of this call.
        let picker = unsafe { JObject::from_raw(env, picker.cast()) };
        complete(request_id(env, &picker)?, Ok(None));
        Ok(())
    });
}
