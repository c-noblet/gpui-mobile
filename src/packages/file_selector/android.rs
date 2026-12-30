// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! The Storage Access Framework, through `GpuiRequestActivity`.

use super::{FileError, OpenFileOptions, SaveFileOptions, SelectedFile, TypeGroup};
use crate::android::java::{self, JavaResult};
use crate::android::picker::ImportError;
use crate::android::picking::{Picked, pick};
use jni::Env;
use jni::objects::{JObject, JValue};
use std::path::PathBuf;

#[path = "android_save.rs"]
pub(crate) mod save;

const OPEN: &str = "android.intent.action.OPEN_DOCUMENT";
const CREATE: &str = "android.intent.action.CREATE_DOCUMENT";
const TREE: &str = "android.intent.action.OPEN_DOCUMENT_TREE";
const OPENABLE: &str = "android.intent.category.OPENABLE";
/// `FLAG_GRANT_READ_URI_PERMISSION | FLAG_GRANT_WRITE_URI_PERMISSION`.
const GRANT_READ_WRITE: i32 = 3;

fn open(options: &OpenFileOptions, multiple: bool) -> Result<Vec<SelectedFile>, FileError> {
    let types = mime_types(&options.accept_type_groups);
    let picked = pick(move |env| {
        let intent = java::new_intent(env, OPEN)?;
        java::add_category(env, &intent, OPENABLE)?;
        java::put_bool(
            env,
            &intent,
            "android.intent.extra.ALLOW_MULTIPLE",
            multiple,
        )?;
        accept(env, &intent, &types)?;
        Ok(intent)
    })?;
    let Some(picked) = picked else {
        return Ok(Vec::new());
    };
    let uris = picked.uris()?;
    let files = picked.import(&uris, options.max_bytes)?;
    Ok(files.into_iter().map(selected).collect())
}

impl From<ImportError> for FileError {
    fn from(error: ImportError) -> Self {
        match error {
            ImportError::TooLarge { name, max_bytes } => Self::TooLarge { name, max_bytes },
            ImportError::Other(message) => Self::Other(message),
        }
    }
}

fn selected(file: PathBuf) -> SelectedFile {
    let name = file
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    SelectedFile {
        path: file.to_string_lossy().into_owned(),
        name,
    }
}

fn accept(env: &mut Env<'_>, intent: &JObject<'_>, types: &[String]) -> JavaResult<()> {
    match types {
        [only] => java::set_type(env, intent, only),
        _ => {
            java::set_type(env, intent, "*/*")?;
            if types.is_empty() {
                return Ok(());
            }
            let types: Vec<&str> = types.iter().map(String::as_str).collect();
            let array = java::string_array(env, &types)?;
            let key = env.new_string("android.intent.extra.MIME_TYPES")?;
            env.call_method(
                intent,
                jni::jni_str!("putExtra"),
                jni::jni_sig!("(Ljava/lang/String;[Ljava/lang/String;)Landroid/content/Intent;"),
                &[JValue::Object(&key), JValue::Object(&array)],
            )?;
            Ok(())
        }
    }
}

pub(super) fn open_file(options: &OpenFileOptions) -> Result<Option<SelectedFile>, FileError> {
    Ok(open(options, false)?.into_iter().next())
}

pub(super) fn open_files(options: &OpenFileOptions) -> Result<Vec<SelectedFile>, FileError> {
    open(options, true)
}

/// The address of what was created or chosen, with a grant the app keeps: a
/// document to write or a directory cannot be copied into the cache.
fn keep(picked: Option<Picked>) -> Result<Option<String>, String> {
    let Some(picked) = picked else {
        return Ok(None);
    };
    let (Some(data), Some(uri)) = (&picked.data, picked.uris()?.into_iter().next()) else {
        return Ok(None);
    };
    java::call(|env, activity| {
        let flags = env
            .call_method(data, jni::jni_str!("getFlags"), jni::jni_sig!("()I"), &[])?
            .i()?;
        let resolver = env
            .call_method(
                activity,
                jni::jni_str!("getContentResolver"),
                jni::jni_sig!("()Landroid/content/ContentResolver;"),
                &[],
            )?
            .l()?;
        let kept = env.call_method(
            &resolver,
            jni::jni_str!("takePersistableUriPermission"),
            jni::jni_sig!("(Landroid/net/Uri;I)V"),
            &[JValue::Object(&uri), JValue::Int(flags & GRANT_READ_WRITE)],
        );
        // Not every provider gives a lasting grant. The document is there all the
        // same, so its address is still the answer.
        if let Err(error) = kept {
            let error = crate::android::jni::take_exception(env).unwrap_or(error.to_string());
            log::warn!("no lasting grant on the document: {error}");
        }
        crate::android::import::string_of(env, &uri, jni::jni_str!("toString"))
    })
}

pub(super) fn get_save_path(options: &SaveFileOptions) -> Result<Option<String>, String> {
    // No bytes: should the process die, the empty document is deleted.
    let (_pending, picked) = save::ask(options, None)?;
    keep(picked)
}

pub(super) fn get_directory_path(
    _initial_directory: Option<&str>,
) -> Result<Option<String>, String> {
    keep(pick(|env| java::new_intent(env, TREE))?)
}

/// The MIME types of the groups; empty when any file is accepted.
fn mime_types(groups: &[TypeGroup]) -> Vec<String> {
    let mut types = Vec::new();
    for group in groups {
        if !group.mime_types.is_empty() {
            types.extend(group.mime_types.iter().cloned());
        } else if !group.extensions.is_empty() {
            types.extend(group.extensions.iter().map(|ext| extension_to_mime(ext)));
        } else {
            return Vec::new();
        }
    }
    if types.iter().any(|mime| mime == "*/*") {
        types.clear();
    }
    types
}

fn extension_to_mime(ext: &str) -> String {
    match ext.to_lowercase().as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "js" => "application/javascript",
        "json" => "application/json",
        "xml" => "application/xml",
        "zip" => "application/zip",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "csv" => "text/csv",
        _ => "application/octet-stream",
    }
    .to_string()
}
