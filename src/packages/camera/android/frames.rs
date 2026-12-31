//! The third output of the preview session: an `ImageReader` whose luminance is kept.

use super::super::luma::{self, FrameReader, Plane, Shot};
use super::camera2::{self, int_call};
use crate::android::java::{self, JavaResult};
use crate::android::jni as jni_helpers;
use jni::Env;
use jni::objects::{JByteBuffer, JObject, JObjectArray, JValue};
use jni::refs::Global;
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Arc;

const LISTENER: &str = "io.github.c_noblet.gpui_pocket.GpuiCameraFrames";
/// `ImageFormat.YUV_420_888`.
const YUV_420_888: i32 = 35;
/// One being copied, one waiting, one for the camera to fill.
const IMAGES: i32 = 3;
/// The largest preview a capture session is guaranteed to take next to another one.
const LARGEST: (i32, i32) = (1920, 1080);

/// The sources whose listener may still be called, by token.
static SOURCES: Mutex<BTreeMap<u64, Arc<Source>>> = Mutex::new(BTreeMap::new());

struct Source {
    /// Held while an image is read: closing the reader frees its buffers.
    open: Mutex<bool>,
    frames: FrameReader,
    generation: u64,
    sensor: i32,
    front: bool,
}

/// The sizes of a session that hands out frames.
#[derive(Clone, Copy)]
pub(super) struct Sizes {
    pub(super) preview: (i32, i32),
    pub(super) frame: (i32, i32),
}

/// How far the screen is turned from its natural orientation, in degrees.
pub(super) fn display_degrees(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<i32> {
    let display = display(env, activity)?;
    Ok(int_call(env, &display, jni::jni_str!("getRotation"))?.saturating_mul(90))
}

fn display<'local>(env: &mut Env<'local>, activity: &JObject<'_>) -> JavaResult<JObject<'local>> {
    let manager = env
        .call_method(
            activity,
            jni::jni_str!("getWindowManager"),
            jni::jni_sig!("()Landroid/view/WindowManager;"),
            &[],
        )?
        .l()?;
    Ok(env
        .call_method(
            &manager,
            jni::jni_str!("getDefaultDisplay"),
            jni::jni_sig!("()Landroid/view/Display;"),
            &[],
        )?
        .l()?)
}

/// The long and short side of the screen, at most 1920x1080.
fn limit(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<(i32, i32)> {
    let display = display(env, activity)?;
    let point = env.new_object(
        jni::jni_str!("android/graphics/Point"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    env.call_method(
        &display,
        jni::jni_str!("getRealSize"),
        jni::jni_sig!("(Landroid/graphics/Point;)V"),
        &[JValue::Object(&point)],
    )?;
    let x = camera2::int_field(env, &point, jni::jni_str!("x"))?;
    let y = camera2::int_field(env, &point, jni::jni_str!("y"))?;
    Ok((x.max(y).min(LARGEST.0), x.min(y).min(LARGEST.1)))
}

/// Preview and frame sizes for the camera `name` when frames up to `wanted` are asked
/// for. `LEGACY` devices guarantee a preview, a YUV output no larger than a preview
/// and a full-size JPEG together.
pub(super) fn sizes(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    name: &str,
    preview: (i32, i32),
    wanted: (i32, i32),
) -> JavaResult<Sizes> {
    let limit = limit(env, activity)?;
    let (previews, frames) = camera2::preview_and_yuv_sizes(env, activity, name, YUV_420_888)?;
    let fits = preview.0.max(preview.1) <= limit.0 && preview.0.min(preview.1) <= limit.1;
    let preview = match fits {
        true => preview,
        false => luma::frame_size(&previews, limit, preview).ok_or("no preview size")?,
    };
    let bound = (
        wanted.0.max(wanted.1).min(limit.0),
        wanted.0.min(wanted.1).min(limit.1),
    );
    let frame = luma::frame_size(&frames, bound, preview).ok_or("the camera gives no frames")?;
    Ok(Sizes { preview, frame })
}

/// The reader of one capture session.
pub(super) struct Feed {
    token: u64,
    source: Arc<Source>,
    reader: Global<JObject<'static>>,
    pub(super) surface: Global<JObject<'static>>,
}

impl Feed {
    pub(super) fn open(
        env: &mut Env<'_>,
        activity: &JObject<'_>,
        size: (i32, i32),
        handler: &JObject<'_>,
        frames: &FrameReader,
        (sensor, front): (i32, bool),
    ) -> JavaResult<Self> {
        let token = super::token();
        let reader = camera2::image_reader(env, size, YUV_420_888, IMAGES)?;
        let surface = camera2::reader_surface(env, &reader)?;
        let surface = env.new_global_ref(&surface)?;
        let class = jni_helpers::load_class(env, activity, LISTENER)?;
        let listener = env.new_object(
            &class,
            jni::jni_sig!("(J)V"),
            &[JValue::Long(token.cast_signed())],
        )?;
        let source = Arc::new(Source {
            open: Mutex::new(true),
            frames: frames.clone(),
            generation: frames.generation(),
            sensor,
            front,
        });
        SOURCES.lock().insert(token, source.clone());
        let feed = Self {
            token,
            source,
            reader,
            surface,
        };
        let listening = java::in_frame(env, |env| listen(env, &feed.reader, &listener, handler));
        match listening {
            Ok(()) => Ok(feed),
            Err(error) => {
                feed.close(env);
                Err(error.into())
            }
        }
    }

    /// Closes the reader and empties the frames: none comes after this.
    pub(super) fn close(self, env: &mut Env<'_>) {
        SOURCES.lock().remove(&self.token);
        let mut open = self.source.open.lock();
        *open = false;
        let none = JObject::null();
        let closed = java::in_frame(env, |env| {
            listen(env, &self.reader, &none, &none)?;
            camera2::run(env, &self.reader, jni::jni_str!("close"))
        });
        if let Err(error) = closed {
            log::debug!("camera: {error}");
        }
        self.source.frames.clear();
    }
}

fn listen(
    env: &mut Env<'_>,
    reader: &JObject<'_>,
    listener: &JObject<'_>,
    handler: &JObject<'_>,
) -> JavaResult<()> {
    env.call_method(
        reader,
        jni::jni_str!("setOnImageAvailableListener"),
        jni::jni_sig!(
            "(Landroid/media/ImageReader$OnImageAvailableListener;Landroid/os/Handler;)V"
        ),
        &[JValue::Object(listener), JValue::Object(handler)],
    )?;
    Ok(())
}

/// Takes the newest image of the reader, keeps its luminance and closes it.
fn take(env: &mut Env<'_>, reader: &JObject<'_>, source: &Source, degrees: i32) -> JavaResult<()> {
    let image = env
        .call_method(
            reader,
            jni::jni_str!("acquireLatestImage"),
            jni::jni_sig!("()Landroid/media/Image;"),
            &[],
        )?
        .l()?;
    if image.is_null() {
        return Ok(());
    }
    // In a frame of its own, so that no exception is pending at the close.
    let copied = java::in_frame(env, |env| copy(env, &image, source, degrees));
    camera2::run(env, &image, jni::jni_str!("close"))?;
    Ok(copied?)
}

fn copy(env: &mut Env<'_>, image: &JObject<'_>, source: &Source, degrees: i32) -> JavaResult<()> {
    let width = int_call(env, image, jni::jni_str!("getWidth"))?;
    let height = int_call(env, image, jni::jni_str!("getHeight"))?;
    let planes = env
        .call_method(
            image,
            jni::jni_str!("getPlanes"),
            jni::jni_sig!("()[Landroid/media/Image$Plane;"),
            &[],
        )?
        .l()?;
    let planes = env.cast_local::<JObjectArray>(planes)?;
    let plane = planes.get_element(env, 0)?;
    let row_stride = int_call(env, &plane, jni::jni_str!("getRowStride"))?;
    let pixel_stride = int_call(env, &plane, jni::jni_str!("getPixelStride"))?;
    let buffer = env
        .call_method(
            &plane,
            jni::jni_str!("getBuffer"),
            jni::jni_sig!("()Ljava/nio/ByteBuffer;"),
            &[],
        )?
        .l()?;
    let buffer = env.cast_local::<JByteBuffer>(buffer)?;
    let address = env.get_direct_buffer_address(&buffer)?;
    let length = env.get_direct_buffer_capacity(&buffer)?;
    // SAFETY: the plane of an open image is a direct buffer of `length` bytes, read
    // before the image is closed, while `Source::open` keeps the reader open.
    let bytes = unsafe { std::slice::from_raw_parts(address, length) };

    let size = |value: i32| usize::try_from(value).unwrap_or(0);
    let layout = Plane {
        width: size(width),
        height: size(height),
        row_stride: size(row_stride),
        pixel_stride: size(pixel_stride),
    };
    let mut data = source.frames.buffer();
    let (columns, rows) = luma::pack(bytes, layout, 1, Arc::make_mut(&mut data))
        .ok_or("the camera gave a plane that does not fit its size")?;
    let shot = Shot {
        width: u32::try_from(columns).unwrap_or(0),
        height: u32::try_from(rows).unwrap_or(0),
        rotation: luma::upright(source.sensor, degrees, source.front),
        mirrored: source.front,
        data,
    };
    source.frames.publish(source.generation, shot);
    Ok(())
}

/// `GpuiCameraFrames`: the reader of `token` has an image.
///
/// # Safety
/// Called by JNI with a live `ImageReader`.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiCameraFrames_nativeFrame(
    _env: *mut c_void,
    _listener: *mut c_void,
    token: i64,
    reader: *mut c_void,
) {
    let Some(source) = SOURCES.lock().get(&token.cast_unsigned()).cloned() else {
        return;
    };
    super::on_callback(|env, activity| {
        // SAFETY: JNI hands a live local reference for the length of the call.
        let reader = unsafe { JObject::from_raw(env, reader.cast()) };
        // Read at each frame: a half turn does not recreate the activity.
        let degrees = display_degrees(env, activity)?;
        let open = source.open.lock();
        match *open {
            true => take(env, &reader, &source, degrees),
            false => Ok(()),
        }
    });
}
