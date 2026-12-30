// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! The gallery and the camera app, through `GpuiRequestActivity`.

use super::{CameraDevice, ImagePickerOptions, ImageSource, PickedFile};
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
/// The authority of `GpuiCaptureProvider`, after the application id.
const AUTHORITY_SUFFIX: &str = ".gpui.capture";
const CAPTURE_DIRECTORY: &str = "gpui_capture";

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
    let files = picked
        .import(&uris, None)
        .map_err(|error| error.to_string())?;
    Ok(picked_files(files))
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

/// An empty file of the cache for the camera app to fill, and the address
/// `GpuiCaptureProvider` shares it at: without one it only hands back a thumbnail.
fn new_picture() -> Result<(PathBuf, Global<JObject<'static>>), String> {
    java::call(|env, activity| {
        let package = java::package_name(env, activity)?;
        let authority = format!("{package}{AUTHORITY_SUFFIX}");
        let manager = java::package_manager(env, activity)?;
        let asked = env.new_string(&authority)?;
        let provider = env
            .call_method(
                &manager,
                jni::jni_str!("resolveContentProvider"),
                jni::jni_sig!("(Ljava/lang/String;I)Landroid/content/pm/ProviderInfo;"),
                &[JValue::Object(&asked), JValue::Int(0)],
            )?
            .l()?;
        if provider.is_null() {
            return Err("declare GpuiCaptureProvider in the manifest to take pictures".into());
        }

        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis());
        let name = format!("IMG_{millis}.jpg");
        let directory = cache_dir(env, activity)?.join(CAPTURE_DIRECTORY);
        let file = directory.join(&name);
        std::fs::create_dir_all(&directory)
            .and_then(|()| std::fs::File::create(&file))
            .map_err(|error| format!("could not create the picture: {error}"))?;

        let uri = env.new_string(format!("content://{authority}/{name}"))?;
        let uri = env
            .call_static_method(
                jni::jni_str!("android/net/Uri"),
                jni::jni_str!("parse"),
                jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
                &[JValue::Object(&uri)],
            )?
            .l()?;
        Ok((file, env.new_global_ref(&uri)?))
    })
}

fn cache_dir(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<PathBuf> {
    let directory = env
        .call_method(
            activity,
            jni::jni_str!("getCacheDir"),
            jni::jni_sig!("()Ljava/io/File;"),
            &[],
        )?
        .l()?;
    let path = env
        .call_method(
            &directory,
            jni::jni_str!("getAbsolutePath"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let path = java::opt_string(env, &path).ok_or("the app has no cache directory")?;
    Ok(path.into())
}

/// Has the camera app write a picture into the app's cache.
fn take_picture(camera: CameraDevice) -> Result<Vec<PickedFile>, String> {
    let (file, output) = new_picture()?;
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
    });
    let written = std::fs::metadata(&file).is_ok_and(|data| data.len() > 0);
    match taken {
        Ok(Some(_)) if written => Ok(picked_files(vec![file])),
        taken => {
            // Nothing to keep: a picture left here would never be read.
            let _ = std::fs::remove_file(&file);
            match taken {
                Ok(Some(_)) => Err("the camera app saved no picture".into()),
                Ok(None) => Ok(Vec::new()),
                Err(error) => Err(error),
            }
        }
    }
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
