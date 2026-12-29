// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! The gallery and the camera app, through `GpuiRequestActivity`.

use super::{CameraDevice, ImagePickerOptions, ImageSource, PickedFile};
use crate::android::import::Uri;
use crate::android::java::{self, JavaResult};
use crate::android::picking::{Picked, pick};
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use std::path::PathBuf;

const PICK: &str = "android.intent.action.PICK";
const IMAGE_CAPTURE: &str = "android.media.action.IMAGE_CAPTURE";
const VIDEO_CAPTURE: &str = "android.media.action.VIDEO_CAPTURE";
/// `FLAG_GRANT_READ_URI_PERMISSION | FLAG_GRANT_WRITE_URI_PERMISSION`.
const GRANT_READ_WRITE: i32 = 3;
/// The first API level where an app adds to the media store without a permission.
const SCOPED_STORAGE_SDK: i32 = 29;

fn picked_files(files: Vec<PathBuf>) -> Vec<PickedFile> {
    files
        .into_iter()
        .map(|file| PickedFile {
            name: file
                .file_name()
                .map_or_else(String::new, |name| name.to_string_lossy().into_owned()),
            path: file.to_string_lossy().into_owned(),
        })
        .collect()
}

fn import(picked: Option<Picked>) -> Result<Vec<PickedFile>, String> {
    let Some(picked) = picked else {
        return Ok(Vec::new());
    };
    let uris = picked.uris()?;
    Ok(picked_files(picked.import(&uris)?))
}

fn gallery(mime: &'static str, multiple: bool) -> Result<Vec<PickedFile>, String> {
    import(pick(move |env| {
        let intent = java::new_intent(env, PICK)?;
        java::set_type(env, &intent, mime)?;
        java::put_bool(
            env,
            &intent,
            "android.intent.extra.ALLOW_MULTIPLE",
            multiple,
        )?;
        Ok(intent)
    })?)
}

fn ask_front(env: &mut Env<'_>, intent: &JObject<'_>, camera: CameraDevice) -> JavaResult<()> {
    if camera == CameraDevice::Front {
        java::put_int(env, intent, "android.intent.extras.CAMERA_FACING", 1)?;
        java::put_int(env, intent, "android.intent.extras.LENS_FACING_FRONT", 1)?;
        java::put_bool(env, intent, "android.intent.extra.USE_FRONT_CAMERA", true)?;
    }
    Ok(())
}

fn resolver<'local>(env: &mut Env<'local>, activity: &JObject<'_>) -> JavaResult<JObject<'local>> {
    Ok(env
        .call_method(
            activity,
            jni::jni_str!("getContentResolver"),
            jni::jni_sig!("()Landroid/content/ContentResolver;"),
            &[],
        )?
        .l()?)
}

/// An empty picture in the media store for the camera app to fill: without one it
/// only hands back a thumbnail.
fn new_picture() -> Result<Uri, String> {
    java::call(|env, activity| {
        if java::sdk_int(env)? < SCOPED_STORAGE_SDK {
            return Err("taking a picture needs Android 10".into());
        }
        let values = env.new_object(
            jni::jni_str!("android/content/ContentValues"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis());
        let name = format!("IMG_{millis}.jpg");
        for (key, value) in [
            ("_display_name", name.as_str()),
            ("mime_type", "image/jpeg"),
        ] {
            let key = env.new_string(key)?;
            let value = env.new_string(value)?;
            env.call_method(
                &values,
                jni::jni_str!("put"),
                jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)V"),
                &[JValue::Object(&key), JValue::Object(&value)],
            )?;
        }
        let collection = env.new_string("content://media/external/images/media")?;
        let collection = env
            .call_static_method(
                jni::jni_str!("android/net/Uri"),
                jni::jni_str!("parse"),
                jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
                &[JValue::Object(&collection)],
            )?
            .l()?;
        let resolver = resolver(env, activity)?;
        let uri = env
            .call_method(
                &resolver,
                jni::jni_str!("insert"),
                jni::jni_sig!(
                    "(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;"
                ),
                &[JValue::Object(&collection), JValue::Object(&values)],
            )?
            .l()?;
        if uri.is_null() {
            return Err("the media store took no new picture".into());
        }
        Ok(env.new_global_ref(&uri)?)
    })
}

fn delete(uri: &Uri) {
    let deleted = java::call(|env, activity| {
        let resolver = resolver(env, activity)?;
        let none = JObject::null();
        env.call_method(
            &resolver,
            jni::jni_str!("delete"),
            jni::jni_sig!("(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I"),
            &[
                JValue::Object(uri),
                JValue::Object(&none),
                JValue::Object(&none),
            ],
        )?;
        Ok(())
    });
    if let Err(error) = deleted {
        log::warn!("image_picker: could not remove the temporary picture: {error}");
    }
}

/// Takes a picture into the media store, then moves it to the app's cache.
fn take_picture(camera: CameraDevice) -> Result<Vec<PickedFile>, String> {
    let picture = new_picture()?;
    let output: Global<JObject<'static>> =
        java::call(|env, _| Ok(env.new_global_ref(picture.as_obj())?))?;
    let taken = pick(move |env| {
        let intent = java::new_intent(env, IMAGE_CAPTURE)?;
        let key = env.new_string("output")?;
        env.call_method(
            &intent,
            jni::jni_str!("putExtra"),
            jni::jni_sig!("(Ljava/lang/String;Landroid/os/Parcelable;)Landroid/content/Intent;"),
            &[JValue::Object(&key), JValue::Object(&output)],
        )?;
        java::add_flags(env, &intent, GRANT_READ_WRITE)?;
        ask_front(env, &intent, camera)?;
        Ok(intent)
    })
    .and_then(|taken| match taken {
        Some(taken) => {
            let uris = [java::call(|env, _| {
                Ok(env.new_global_ref(picture.as_obj())?)
            })?];
            Ok(picked_files(taken.import(&uris)?))
        }
        None => Ok(Vec::new()),
    });
    delete(&picture);
    taken
}

pub(super) fn pick_image(options: &ImagePickerOptions) -> Result<Option<PickedFile>, String> {
    let files = match options.source {
        ImageSource::Gallery => gallery("image/*", false)?,
        ImageSource::Camera => take_picture(options.preferred_camera)?,
    };
    Ok(files.into_iter().next())
}

pub(super) fn pick_multi_image(
    _max_width: Option<f64>,
    _max_height: Option<f64>,
    _image_quality: Option<u8>,
) -> Result<Vec<PickedFile>, String> {
    gallery("image/*", true)
}

pub(super) fn pick_video(
    source: ImageSource,
    preferred_camera: CameraDevice,
) -> Result<Option<PickedFile>, String> {
    let files = match source {
        ImageSource::Gallery => gallery("video/*", false)?,
        ImageSource::Camera => import(pick(move |env| {
            let intent = java::new_intent(env, VIDEO_CAPTURE)?;
            ask_front(env, &intent, preferred_camera)?;
            Ok(intent)
        })?)?,
    };
    Ok(files.into_iter().next())
}
