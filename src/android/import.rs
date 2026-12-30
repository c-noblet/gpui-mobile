//! Copies what a picker returned into the app's cache: the grant on a `content://`
//! URI ends with the Activity that received it, a file of ours stays readable.

use super::java::{self, JavaResult, opt_string};
use super::picker::import_name;
use jni::Env;
use jni::objects::{JByteArray, JObject, JValue};
use jni::refs::Global;
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) type Uri = Global<JObject<'static>>;

/// `getUri()` of every item of the result, or else its one `getData()`.
pub(crate) fn picked_uris(env: &mut Env<'_>, data: &JObject<'_>) -> JavaResult<Vec<Uri>> {
    let clip = env
        .call_method(
            data,
            jni::jni_str!("getClipData"),
            jni::jni_sig!("()Landroid/content/ClipData;"),
            &[],
        )?
        .l()?;
    if clip.is_null() {
        let uri = env
            .call_method(
                data,
                jni::jni_str!("getData"),
                jni::jni_sig!("()Landroid/net/Uri;"),
                &[],
            )?
            .l()?;
        return Ok(match uri.is_null() {
            true => Vec::new(),
            false => vec![env.new_global_ref(&uri)?],
        });
    }
    let count = env
        .call_method(
            &clip,
            jni::jni_str!("getItemCount"),
            jni::jni_sig!("()I"),
            &[],
        )?
        .i()?;
    let mut uris = Vec::new();
    for index in 0..count {
        let uri = java::in_frame(env, |env| item_uri(env, &clip, index))?;
        uris.extend(uri);
    }
    Ok(uris)
}

fn item_uri(env: &mut Env<'_>, clip: &JObject<'_>, index: i32) -> JavaResult<Option<Uri>> {
    let item = env
        .call_method(
            clip,
            jni::jni_str!("getItemAt"),
            jni::jni_sig!("(I)Landroid/content/ClipData$Item;"),
            &[JValue::Int(index)],
        )?
        .l()?;
    let uri = env
        .call_method(
            &item,
            jni::jni_str!("getUri"),
            jni::jni_sig!("()Landroid/net/Uri;"),
            &[],
        )?
        .l()?;
    Ok(match uri.is_null() {
        true => None,
        false => Some(env.new_global_ref(&uri)?),
    })
}

/// Calls a method of `target` that takes nothing and returns a `String`, maybe null.
pub(crate) fn string_of(
    env: &mut Env<'_>,
    target: &JObject<'_>,
    method: &jni::strings::JNIStr,
) -> JavaResult<Option<String>> {
    let value = env
        .call_method(target, method, jni::jni_sig!("()Ljava/lang/String;"), &[])?
        .l()?;
    Ok(opt_string(env, &value))
}

/// `OpenableColumns.DISPLAY_NAME` of a document.
pub(crate) fn display_name(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    uri: &JObject<'_>,
) -> JavaResult<Option<String>> {
    column(env, resolver, uri, "_display_name")
}

/// `OpenableColumns.SIZE` of a document, when its provider says it.
pub(crate) fn declared_size(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    uri: &JObject<'_>,
) -> JavaResult<Option<u64>> {
    Ok(column(env, resolver, uri, "_size")?.and_then(|size| size.parse().ok()))
}

/// One column of a document, as text.
fn column(
    env: &mut Env<'_>,
    resolver: &JObject<'_>,
    uri: &JObject<'_>,
    wanted: &str,
) -> JavaResult<Option<String>> {
    let column = env.new_string(wanted)?;
    let columns = env.new_object_type_array::<jni::objects::JString>(1, &column)?;
    let none = JObject::null();
    let cursor = env
        .call_method(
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
        )?
        .l()?;
    if cursor.is_null() {
        return Ok(None);
    }
    let first = env
        .call_method(
            &cursor,
            jni::jni_str!("moveToFirst"),
            jni::jni_sig!("()Z"),
            &[],
        )?
        .z()?;
    let name = if first {
        let value = env
            .call_method(
                &cursor,
                jni::jni_str!("getString"),
                jni::jni_sig!("(I)Ljava/lang/String;"),
                &[JValue::Int(0)],
            )?
            .l()?;
        opt_string(env, &value)
    } else {
        None
    };
    env.call_method(&cursor, jni::jni_str!("close"), jni::jni_sig!("()V"), &[])?;
    Ok(name)
}

/// Copies the Java stream `input` into `file`.
#[expect(clippy::cast_sign_loss, reason = "read returns -1 or a length")]
fn copy_stream(env: &mut Env<'_>, input: &JObject<'_>, file: &Path) -> JavaResult<()> {
    const CHUNK: usize = 64 * 1024;
    let mut output = std::fs::File::create(file).map_err(|error| error.to_string())?;
    let array: JByteArray<'_> = env.new_byte_array(CHUNK)?;
    let mut bytes = vec![0i8; CHUNK];
    loop {
        let read = env
            .call_method(
                input,
                jni::jni_str!("read"),
                jni::jni_sig!("([B)I"),
                &[JValue::Object(&array)],
            )?
            .i()?;
        if read < 0 {
            return Ok(());
        }
        let chunk = bytes
            .get_mut(..read as usize)
            .ok_or("read returned more than the buffer holds")?;
        array.get_region(env, 0, chunk)?;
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
) -> JavaResult<PathBuf> {
    let display = display_name(env, resolver, uri)?;
    let last = string_of(env, uri, jni::jni_str!("getLastPathSegment"))?;
    let file = directory.join(import_name(display, last));
    std::fs::create_dir(directory)
        .map_err(|error| format!("Could not create import directory: {error}"))?;
    let input = env
        .call_method(
            resolver,
            jni::jni_str!("openInputStream"),
            jni::jni_sig!("(Landroid/net/Uri;)Ljava/io/InputStream;"),
            &[JValue::Object(uri)],
        )
        .and_then(|value| value.l());
    let copied = match input {
        Err(error) => Err(error.into()),
        Ok(input) if input.is_null() => Err("Could not read selected document".into()),
        Ok(input) => {
            let copied = copy_stream(env, &input, &file);
            // A failed read leaves its exception pending: `close` would replace it.
            if copied.is_ok() {
                env.call_method(&input, jni::jni_str!("close"), jni::jni_sig!("()V"), &[])?;
            }
            copied
        }
    };
    if copied.is_err() {
        remove_import(&file);
    }
    copied.map(|()| file)
}

fn remove_import(file: &Path) {
    let _ = std::fs::remove_file(file);
    if let Some(directory) = file.parent() {
        let _ = std::fs::remove_dir(directory);
    }
}

pub(crate) fn resolver<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    Ok(env
        .call_method(
            context,
            jni::jni_str!("getContentResolver"),
            jni::jni_sig!("()Landroid/content/ContentResolver;"),
            &[],
        )?
        .l()?)
}

/// The app's cache directory.
pub(crate) fn cache_dir(env: &mut Env<'_>, context: &JObject<'_>) -> JavaResult<String> {
    let cache = env
        .call_method(
            context,
            jni::jni_str!("getCacheDir"),
            jni::jni_sig!("()Ljava/io/File;"),
            &[],
        )?
        .l()?;
    Ok(string_of(env, &cache, jni::jni_str!("getAbsolutePath"))?
        .ok_or("the app has no cache directory")?)
}

/// Imports every document, or none.
pub(crate) fn import_all(
    env: &mut Env<'_>,
    context: &JObject<'_>,
    uris: &[Uri],
) -> JavaResult<Vec<PathBuf>> {
    let resolver = resolver(env, context)?;
    let cache = cache_dir(env, context)?;
    // Unique across requests and processes: an earlier import may still be there.
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());

    let mut imported = Vec::new();
    for (index, uri) in uris.iter().enumerate() {
        let directory = Path::new(&cache).join(format!("gpui-import-{stamp:x}-{index}"));
        match java::in_frame(env, |env| import(env, &resolver, uri, &directory)) {
            Ok(file) => imported.push(file),
            Err(error) => {
                imported.iter().for_each(|file| remove_import(file));
                return Err(error.into());
            }
        }
    }
    Ok(imported)
}
