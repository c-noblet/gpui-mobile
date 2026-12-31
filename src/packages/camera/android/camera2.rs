//! The Camera2 and `MediaRecorder` calls, without any state of ours.

use super::super::geometry;
use super::super::{CameraDescription, CameraLensDirection, ResolutionPreset};
use crate::android::java::{self, JavaResult};
use crate::android::jni as jni_helpers;
use jni::Env;
use jni::objects::{JByteBuffer, JIntArray, JObject, JObjectArray, JValue};
use jni::refs::Global;
use jni::strings::JNIStr;
use parking_lot::Mutex;
use std::sync::Arc;

const DEVICE_CALLBACK: &str = "io.github.c_noblet.gpui_pocket.GpuiCameraDevice";
const SESSION_CALLBACK: &str = "io.github.c_noblet.gpui_pocket.GpuiCameraSession";
const PREVIEW_LISTENER: &str = "io.github.c_noblet.gpui_pocket.GpuiCameraPreview";

const JPEG: i32 = 256;

/// `CameraDevice.TEMPLATE_*`.
pub(super) const TEMPLATE_PREVIEW: i32 = 1;
pub(super) const TEMPLATE_STILL: i32 = 2;
pub(super) const TEMPLATE_RECORD: i32 = 3;

/// What a camera can do, and the sizes chosen for it.
#[derive(Clone, Copy)]
pub(super) struct Info {
    pub(super) flash: bool,
    pub(super) autofocus: bool,
    /// One bit for each `CONTROL_AF_MODE_*` the lens has.
    pub(super) af_modes: u32,
    pub(super) orientation: i32,
    pub(super) front: bool,
    pub(super) exposure_lock: bool,
    pub(super) max_zoom: f32,
    pub(super) sensor: [i32; 4],
    pub(super) preview: (i32, i32),
    pub(super) photo: (i32, i32),
    pub(super) video: (i32, i32),
}

/// The settings of one capture request.
pub(super) struct Request {
    pub(super) template: i32,
    pub(super) af_mode: i32,
    pub(super) af_trigger: bool,
    pub(super) ae_mode: i32,
    pub(super) flash_mode: i32,
    pub(super) ae_lock: bool,
    pub(super) crop: [i32; 4],
}

fn manager<'local>(env: &mut Env<'local>, activity: &JObject<'_>) -> JavaResult<JObject<'local>> {
    java::system_service(env, activity, "camera")
}

fn characteristics<'local>(
    env: &mut Env<'local>,
    manager: &JObject<'_>,
    id: &str,
) -> JavaResult<JObject<'local>> {
    let id = env.new_string(id)?;
    Ok(env
        .call_method(
            manager,
            jni::jni_str!("getCameraCharacteristics"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/hardware/camera2/CameraCharacteristics;"),
            &[JValue::Object(&id)],
        )?
        .l()?)
}

/// One entry of `CameraCharacteristics`, null when the camera does not have it.
fn entry<'local>(
    env: &mut Env<'local>,
    characteristics: &JObject<'_>,
    name: &JNIStr,
) -> JavaResult<JObject<'local>> {
    let key = env
        .get_static_field(
            jni::jni_str!("android/hardware/camera2/CameraCharacteristics"),
            name,
            jni::jni_sig!("Landroid/hardware/camera2/CameraCharacteristics$Key;"),
        )?
        .l()?;
    Ok(env
        .call_method(
            characteristics,
            jni::jni_str!("get"),
            jni::jni_sig!(
                "(Landroid/hardware/camera2/CameraCharacteristics$Key;)Ljava/lang/Object;"
            ),
            &[JValue::Object(&key)],
        )?
        .l()?)
}

fn int_entry(
    env: &mut Env<'_>,
    characteristics: &JObject<'_>,
    name: &JNIStr,
) -> JavaResult<Option<i32>> {
    let value = entry(env, characteristics, name)?;
    if value.is_null() {
        return Ok(None);
    }
    Ok(Some(
        env.call_method(&value, jni::jni_str!("intValue"), jni::jni_sig!("()I"), &[])?
            .i()?,
    ))
}

pub(super) fn int_field(env: &mut Env<'_>, object: &JObject<'_>, name: &JNIStr) -> JavaResult<i32> {
    Ok(env.get_field(object, name, jni::jni_sig!("I"))?.i()?)
}

pub(super) fn int_call(env: &mut Env<'_>, object: &JObject<'_>, name: &JNIStr) -> JavaResult<i32> {
    Ok(env
        .call_method(object, name, jni::jni_sig!("()I"), &[])?
        .i()?)
}

/// The values below 32 of an `int[]`, one bit each.
fn bits(env: &mut Env<'_>, array: JObject<'_>) -> JavaResult<u32> {
    if array.is_null() {
        return Ok(0);
    }
    let array = env.cast_local::<JIntArray>(array)?;
    let mut values = vec![0; array.len(env)?];
    array.get_region(env, 0, &mut values)?;
    let bit = |value: &i32| {
        u32::try_from(*value)
            .ok()
            .and_then(|at| 1_u32.checked_shl(at))
    };
    Ok(values.iter().filter_map(bit).fold(0, |all, one| all | one))
}

pub(super) fn cameras(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
) -> JavaResult<Vec<CameraDescription>> {
    let manager = manager(env, activity)?;
    let ids = env
        .call_method(
            &manager,
            jni::jni_str!("getCameraIdList"),
            jni::jni_sig!("()[Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let ids = env.cast_local::<JObjectArray>(ids)?;
    let mut cameras = Vec::new();
    for index in 0..ids.len(env)? {
        let camera = java::in_frame(env, |env| {
            let id = ids.get_element(env, index)?;
            let name = jni_helpers::get_string(env, &id);
            let characteristics = characteristics(env, &manager, &name)?;
            let facing = int_entry(env, &characteristics, jni::jni_str!("LENS_FACING"))?;
            let orientation =
                int_entry(env, &characteristics, jni::jni_str!("SENSOR_ORIENTATION"))?;
            Ok(CameraDescription {
                name,
                lens_direction: match facing {
                    Some(0) => CameraLensDirection::Front,
                    Some(1) => CameraLensDirection::Back,
                    _ => CameraLensDirection::External,
                },
                sensor_orientation: orientation.unwrap_or(0),
            })
        })?;
        cameras.push(camera);
    }
    Ok(cameras)
}

fn sizes(env: &mut Env<'_>, array: JObject<'_>) -> JavaResult<Vec<(i32, i32)>> {
    if array.is_null() {
        return Ok(Vec::new());
    }
    let array = env.cast_local::<JObjectArray>(array)?;
    let mut sizes = Vec::new();
    for index in 0..array.len(env)? {
        sizes.push(java::in_frame(env, |env| {
            let size = array.get_element(env, index)?;
            Ok((
                int_call(env, &size, jni::jni_str!("getWidth"))?,
                int_call(env, &size, jni::jni_str!("getHeight"))?,
            ))
        })?);
    }
    Ok(sizes)
}

fn class_sizes(
    env: &mut Env<'_>,
    map: &JObject<'_>,
    class: &JNIStr,
) -> JavaResult<Vec<(i32, i32)>> {
    let class = env.find_class(class)?;
    let array = env
        .call_method(
            map,
            jni::jni_str!("getOutputSizes"),
            jni::jni_sig!("(Ljava/lang/Class;)[Landroid/util/Size;"),
            &[JValue::Object(&class)],
        )?
        .l()?;
    sizes(env, array)
}

pub(super) fn info(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    id: &str,
    preset: ResolutionPreset,
) -> JavaResult<Info> {
    let manager = manager(env, activity)?;
    let characteristics = characteristics(env, &manager, id)?;

    let flash = flag(env, &characteristics, jni::jni_str!("FLASH_INFO_AVAILABLE"))?;
    let exposure_lock = flag(
        env,
        &characteristics,
        jni::jni_str!("CONTROL_AE_LOCK_AVAILABLE"),
    )?;
    let modes = entry(
        env,
        &characteristics,
        jni::jni_str!("CONTROL_AF_AVAILABLE_MODES"),
    )?;
    let af_modes = bits(env, modes)?;
    let autofocus = af_modes & (1 << geometry::AF_AUTO) != 0;
    let orientation = int_entry(env, &characteristics, jni::jni_str!("SENSOR_ORIENTATION"))?;
    // `LENS_FACING_FRONT` is 0.
    let facing = int_entry(env, &characteristics, jni::jni_str!("LENS_FACING"))?;

    let max_zoom = max_zoom(env, &characteristics)?;

    let rect = entry(
        env,
        &characteristics,
        jni::jni_str!("SENSOR_INFO_ACTIVE_ARRAY_SIZE"),
    )?;
    let sensor = [
        int_field(env, &rect, jni::jni_str!("left"))?,
        int_field(env, &rect, jni::jni_str!("top"))?,
        int_field(env, &rect, jni::jni_str!("right"))?,
        int_field(env, &rect, jni::jni_str!("bottom"))?,
    ];

    let [preview, photo, video] = output_sizes(env, &characteristics, preset)?;

    Ok(Info {
        flash,
        autofocus,
        af_modes,
        orientation: orientation.unwrap_or(0),
        front: facing == Some(0),
        exposure_lock,
        max_zoom,
        sensor,
        preview,
        photo,
        video,
    })
}

fn max_zoom(env: &mut Env<'_>, characteristics: &JObject<'_>) -> JavaResult<f32> {
    let zoom = entry(
        env,
        characteristics,
        jni::jni_str!("SCALER_AVAILABLE_MAX_DIGITAL_ZOOM"),
    )?;
    if zoom.is_null() {
        return Ok(1.0);
    }
    Ok(env
        .call_method(
            &zoom,
            jni::jni_str!("floatValue"),
            jni::jni_sig!("()F"),
            &[],
        )?
        .f()?)
}

fn flag(env: &mut Env<'_>, characteristics: &JObject<'_>, name: &JNIStr) -> JavaResult<bool> {
    let value = entry(env, characteristics, name)?;
    if value.is_null() {
        return Ok(false);
    }
    Ok(env
        .call_method(
            &value,
            jni::jni_str!("booleanValue"),
            jni::jni_sig!("()Z"),
            &[],
        )?
        .z()?)
}

fn stream_map<'local>(
    env: &mut Env<'local>,
    characteristics: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    entry(
        env,
        characteristics,
        jni::jni_str!("SCALER_STREAM_CONFIGURATION_MAP"),
    )
}

fn format_sizes(env: &mut Env<'_>, map: &JObject<'_>, format: i32) -> JavaResult<Vec<(i32, i32)>> {
    let array = env
        .call_method(
            map,
            jni::jni_str!("getOutputSizes"),
            jni::jni_sig!("(I)[Landroid/util/Size;"),
            &[JValue::Int(format)],
        )?
        .l()?;
    sizes(env, array)
}

pub(super) type SizeList = Vec<(i32, i32)>;

/// The sizes a preview can have, and those of the images of `format`.
pub(super) fn preview_and_yuv_sizes(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    id: &str,
    format: i32,
) -> JavaResult<(SizeList, SizeList)> {
    let manager = manager(env, activity)?;
    let characteristics = characteristics(env, &manager, id)?;
    let map = stream_map(env, &characteristics)?;
    let preview = class_sizes(env, &map, jni::jni_str!("android/graphics/SurfaceTexture"))?;
    Ok((preview, format_sizes(env, &map, format)?))
}

/// The preview, photo and video sizes closest to the preset.
fn output_sizes(
    env: &mut Env<'_>,
    characteristics: &JObject<'_>,
    preset: ResolutionPreset,
) -> JavaResult<[(i32, i32); 3]> {
    let map = stream_map(env, characteristics)?;
    let preview = class_sizes(env, &map, jni::jni_str!("android/graphics/SurfaceTexture"))?;
    let video = class_sizes(env, &map, jni::jni_str!("android/media/MediaRecorder"))?;
    let photo = format_sizes(env, &map, JPEG)?;
    let choose = |sizes: &[(i32, i32)]| {
        geometry::choose_size(sizes, preset).ok_or("the camera offers no size")
    };
    Ok([choose(&preview)?, choose(&photo)?, choose(&video)?])
}

/// The `Handler` of a new thread: the camera answers there, so that no call waits on
/// the UI thread or on GPUI's.
fn new_handler(env: &mut Env<'_>) -> JavaResult<Global<JObject<'static>>> {
    let name = env.new_string("GpuiCamera")?;
    let thread = env.new_object(
        jni::jni_str!("android/os/HandlerThread"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&name)],
    )?;
    env.call_method(&thread, jni::jni_str!("start"), jni::jni_sig!("()V"), &[])?;
    let looper = env
        .call_method(
            &thread,
            jni::jni_str!("getLooper"),
            jni::jni_sig!("()Landroid/os/Looper;"),
            &[],
        )?
        .l()?;
    let handler = env.new_object(
        jni::jni_str!("android/os/Handler"),
        jni::jni_sig!("(Landroid/os/Looper;)V"),
        &[JValue::Object(&looper)],
    )?;
    Ok(env.new_global_ref(&handler)?)
}

/// The one thread every camera answers on. It never quits: an answer that comes late
/// still has to arrive, to close what it brings.
pub(super) fn handler(env: &mut Env<'_>) -> JavaResult<Arc<Global<JObject<'static>>>> {
    static HANDLER: Mutex<Option<Arc<Global<JObject<'static>>>>> = Mutex::new(None);
    let mut handler = HANDLER.lock();
    if let Some(handler) = handler.as_ref() {
        return Ok(handler.clone());
    }
    let new = Arc::new(new_handler(env)?);
    *handler = Some(new.clone());
    Ok(new)
}

fn callback<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
    class: &str,
    token: u64,
) -> JavaResult<JObject<'local>> {
    let class = jni_helpers::load_class(env, activity, class)?;
    Ok(env.new_object(
        &class,
        jni::jni_sig!("(J)V"),
        &[JValue::Long(token.cast_signed())],
    )?)
}

/// Asks for the camera `id`; `GpuiCameraDevice` answers with `token`.
pub(super) fn open(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    id: &str,
    token: u64,
    handler: &JObject<'_>,
) -> JavaResult<()> {
    let manager = manager(env, activity)?;
    let callback = callback(env, activity, DEVICE_CALLBACK, token)?;
    let id = env.new_string(id)?;
    env.call_method(
        &manager,
        jni::jni_str!("openCamera"),
        jni::jni_sig!(
            "(Ljava/lang/String;Landroid/hardware/camera2/CameraDevice$StateCallback;Landroid/os/Handler;)V"
        ),
        &[
            JValue::Object(&id),
            JValue::Object(&callback),
            JValue::Object(handler),
        ],
    )?;
    Ok(())
}

pub(super) fn photo_reader(
    env: &mut Env<'_>,
    size: (i32, i32),
) -> JavaResult<Global<JObject<'static>>> {
    image_reader(env, size, JPEG, 2)
}

pub(super) fn image_reader(
    env: &mut Env<'_>,
    size: (i32, i32),
    format: i32,
    images: i32,
) -> JavaResult<Global<JObject<'static>>> {
    let reader = env
        .call_static_method(
            jni::jni_str!("android/media/ImageReader"),
            jni::jni_str!("newInstance"),
            jni::jni_sig!("(IIII)Landroid/media/ImageReader;"),
            &[
                JValue::Int(size.0),
                JValue::Int(size.1),
                JValue::Int(format),
                JValue::Int(images),
            ],
        )?
        .l()?;
    Ok(env.new_global_ref(&reader)?)
}

pub(super) fn reader_surface<'local>(
    env: &mut Env<'local>,
    reader: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    Ok(env
        .call_method(
            reader,
            jni::jni_str!("getSurface"),
            jni::jni_sig!("()Landroid/view/Surface;"),
            &[],
        )?
        .l()?)
}

/// The JPEG of the newest picture the reader holds, with its width and height.
pub(super) fn take_image(
    env: &mut Env<'_>,
    reader: &JObject<'_>,
) -> JavaResult<Option<(Vec<u8>, i32, i32)>> {
    let image = env
        .call_method(
            reader,
            jni::jni_str!("acquireLatestImage"),
            jni::jni_sig!("()Landroid/media/Image;"),
            &[],
        )?
        .l()?;
    if image.is_null() {
        return Ok(None);
    }
    let width = int_call(env, &image, jni::jni_str!("getWidth"))?;
    let height = int_call(env, &image, jni::jni_str!("getHeight"))?;
    let planes = env
        .call_method(
            &image,
            jni::jni_str!("getPlanes"),
            jni::jni_sig!("()[Landroid/media/Image$Plane;"),
            &[],
        )?
        .l()?;
    let planes = env.cast_local::<JObjectArray>(planes)?;
    let plane = planes.get_element(env, 0)?;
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
    // SAFETY: the plane of an open image is a direct buffer of `length` bytes, copied
    // before the image is closed.
    let bytes = unsafe { std::slice::from_raw_parts(address, length) }.to_vec();
    run(env, &image, jni::jni_str!("close"))?;
    Ok(Some((bytes, width, height)))
}

/// Calls a method that takes and returns nothing.
pub(super) fn run(env: &mut Env<'_>, object: &JObject<'_>, method: &JNIStr) -> JavaResult<()> {
    env.call_method(object, method, jni::jni_sig!("()V"), &[])?;
    Ok(())
}

/// A `TextureView` whose texture is reported for the camera `id`. UI thread only.
pub(super) fn preview_view<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
    id: u32,
) -> JavaResult<JObject<'local>> {
    let view = env.new_object(
        jni::jni_str!("android/view/TextureView"),
        jni::jni_sig!("(Landroid/content/Context;)V"),
        &[JValue::Object(activity)],
    )?;
    let class = jni_helpers::load_class(env, activity, PREVIEW_LISTENER)?;
    let camera = i32::try_from(id).map_err(|_| "no such camera")?;
    let listener = env.new_object(
        &class,
        jni::jni_sig!("(ILandroid/view/TextureView;)V"),
        &[JValue::Int(camera), JValue::Object(&view)],
    )?;
    env.call_method(
        &view,
        jni::jni_str!("setSurfaceTextureListener"),
        jni::jni_sig!("(Landroid/view/TextureView$SurfaceTextureListener;)V"),
        &[JValue::Object(&listener)],
    )?;
    Ok(view)
}

pub(super) fn surface(
    env: &mut Env<'_>,
    texture: &JObject<'_>,
) -> JavaResult<Global<JObject<'static>>> {
    let surface = env.new_object(
        jni::jni_str!("android/view/Surface"),
        jni::jni_sig!("(Landroid/graphics/SurfaceTexture;)V"),
        &[JValue::Object(texture)],
    )?;
    Ok(env.new_global_ref(&surface)?)
}

pub(super) fn set_buffer_size(
    env: &mut Env<'_>,
    texture: &JObject<'_>,
    size: (i32, i32),
) -> JavaResult<()> {
    env.call_method(
        texture,
        jni::jni_str!("setDefaultBufferSize"),
        jni::jni_sig!("(II)V"),
        &[JValue::Int(size.0), JValue::Int(size.1)],
    )?;
    Ok(())
}

/// Turns what a `TextureView` draws, so that it stays upright on a turned screen.
/// `shown` remembers what was last done, as this is asked at every frame.
pub(super) fn turn_view(
    env: &mut Env<'_>,
    view: &JObject<'_>,
    degrees: i32,
    shown: &mut Option<(i32, i32, i32)>,
) -> JavaResult<()> {
    let width = int_call(env, view, jni::jni_str!("getWidth"))?;
    let height = int_call(env, view, jni::jni_str!("getHeight"))?;
    if *shown == Some((degrees, width, height)) || width <= 0 || height <= 0 {
        return Ok(());
    }
    let from = env.new_float_array(8)?;
    from.set_region(env, 0, &geometry::turned_corners(0, width, height))?;
    let to = env.new_float_array(8)?;
    to.set_region(env, 0, &geometry::turned_corners(degrees, width, height))?;
    let matrix = env.new_object(
        jni::jni_str!("android/graphics/Matrix"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    env.call_method(
        &matrix,
        jni::jni_str!("setPolyToPoly"),
        jni::jni_sig!("([FI[FII)Z"),
        &[
            JValue::Object(&from),
            JValue::Int(0),
            JValue::Object(&to),
            JValue::Int(0),
            JValue::Int(4),
        ],
    )?;
    env.call_method(
        view,
        jni::jni_str!("setTransform"),
        jni::jni_sig!("(Landroid/graphics/Matrix;)V"),
        &[JValue::Object(&matrix)],
    )?;
    *shown = Some((degrees, width, height));
    Ok(())
}

/// Asks for a session over `surfaces`; `GpuiCameraSession` answers with `token`.
pub(super) fn create_session(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    device: &JObject<'_>,
    surfaces: &[&JObject<'_>],
    token: u64,
    handler: &JObject<'_>,
) -> JavaResult<()> {
    let list = env.new_object(
        jni::jni_str!("java/util/ArrayList"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    for surface in surfaces {
        env.call_method(
            &list,
            jni::jni_str!("add"),
            jni::jni_sig!("(Ljava/lang/Object;)Z"),
            &[JValue::Object(surface)],
        )?;
    }
    let callback = callback(env, activity, SESSION_CALLBACK, token)?;
    env.call_method(
        device,
        jni::jni_str!("createCaptureSession"),
        jni::jni_sig!(
            "(Ljava/util/List;Landroid/hardware/camera2/CameraCaptureSession$StateCallback;Landroid/os/Handler;)V"
        ),
        &[
            JValue::Object(&list),
            JValue::Object(&callback),
            JValue::Object(handler),
        ],
    )?;
    Ok(())
}

fn set(
    env: &mut Env<'_>,
    builder: &JObject<'_>,
    name: &JNIStr,
    value: &JObject<'_>,
) -> JavaResult<()> {
    let key = env
        .get_static_field(
            jni::jni_str!("android/hardware/camera2/CaptureRequest"),
            name,
            jni::jni_sig!("Landroid/hardware/camera2/CaptureRequest$Key;"),
        )?
        .l()?;
    env.call_method(
        builder,
        jni::jni_str!("set"),
        jni::jni_sig!("(Landroid/hardware/camera2/CaptureRequest$Key;Ljava/lang/Object;)V"),
        &[JValue::Object(&key), JValue::Object(value)],
    )?;
    Ok(())
}

fn set_int(env: &mut Env<'_>, builder: &JObject<'_>, name: &JNIStr, value: i32) -> JavaResult<()> {
    let value = env
        .call_static_method(
            jni::jni_str!("java/lang/Integer"),
            jni::jni_str!("valueOf"),
            jni::jni_sig!("(I)Ljava/lang/Integer;"),
            &[JValue::Int(value)],
        )?
        .l()?;
    set(env, builder, name, &value)
}

fn set_crop(env: &mut Env<'_>, builder: &JObject<'_>, crop: [i32; 4]) -> JavaResult<()> {
    let [left, top, right, bottom] = crop;
    let rect = env.new_object(
        jni::jni_str!("android/graphics/Rect"),
        jni::jni_sig!("(IIII)V"),
        &[
            JValue::Int(left),
            JValue::Int(top),
            JValue::Int(right),
            JValue::Int(bottom),
        ],
    )?;
    set(env, builder, jni::jni_str!("SCALER_CROP_REGION"), &rect)
}

/// A built `CaptureRequest` that draws into `targets`.
pub(super) fn request<'local>(
    env: &mut Env<'local>,
    device: &JObject<'_>,
    targets: &[&JObject<'_>],
    settings: &Request,
) -> JavaResult<JObject<'local>> {
    let builder = env
        .call_method(
            device,
            jni::jni_str!("createCaptureRequest"),
            jni::jni_sig!("(I)Landroid/hardware/camera2/CaptureRequest$Builder;"),
            &[JValue::Int(settings.template)],
        )?
        .l()?;
    for target in targets {
        env.call_method(
            &builder,
            jni::jni_str!("addTarget"),
            jni::jni_sig!("(Landroid/view/Surface;)V"),
            &[JValue::Object(target)],
        )?;
    }

    set_int(
        env,
        &builder,
        jni::jni_str!("CONTROL_AF_MODE"),
        settings.af_mode,
    )?;
    let trigger = i32::from(settings.af_trigger);
    set_int(env, &builder, jni::jni_str!("CONTROL_AF_TRIGGER"), trigger)?;
    set_int(
        env,
        &builder,
        jni::jni_str!("CONTROL_AE_MODE"),
        settings.ae_mode,
    )?;
    set_int(
        env,
        &builder,
        jni::jni_str!("FLASH_MODE"),
        settings.flash_mode,
    )?;

    let lock = env
        .call_static_method(
            jni::jni_str!("java/lang/Boolean"),
            jni::jni_str!("valueOf"),
            jni::jni_sig!("(Z)Ljava/lang/Boolean;"),
            &[JValue::Bool(settings.ae_lock)],
        )?
        .l()?;
    set(env, &builder, jni::jni_str!("CONTROL_AE_LOCK"), &lock)?;

    set_crop(env, &builder, settings.crop)?;

    Ok(env
        .call_method(
            &builder,
            jni::jni_str!("build"),
            jni::jni_sig!("()Landroid/hardware/camera2/CaptureRequest;"),
            &[],
        )?
        .l()?)
}

/// `setRepeatingRequest` or `capture`, by `method`.
pub(super) fn submit(
    env: &mut Env<'_>,
    session: &JObject<'_>,
    method: &JNIStr,
    request: &JObject<'_>,
    handler: &JObject<'_>,
) -> JavaResult<()> {
    let none = JObject::null();
    env.call_method(
        session,
        method,
        jni::jni_sig!(
            "(Landroid/hardware/camera2/CaptureRequest;Landroid/hardware/camera2/CameraCaptureSession$CaptureCallback;Landroid/os/Handler;)I"
        ),
        &[
            JValue::Object(request),
            JValue::Object(&none),
            JValue::Object(handler),
        ],
    )?;
    Ok(())
}

/// A prepared `MediaRecorder` fed by a surface, and that surface.
pub(super) fn recorder(
    env: &mut Env<'_>,
    audio: bool,
    size: (i32, i32),
    path: &str,
) -> JavaResult<(Global<JObject<'static>>, Global<JObject<'static>>)> {
    let recorder = env.new_object(
        jni::jni_str!("android/media/MediaRecorder"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    let prepared = prepare(env, &recorder, audio, size, path);
    if prepared.is_err() {
        // Releasing would replace the exception that says why.
        let failure = jni_helpers::take_exception(env);
        run(env, &recorder, jni::jni_str!("release"))?;
        if let Some(failure) = failure {
            return Err(failure.into());
        }
        prepared?;
    }
    let surface = env
        .call_method(
            &recorder,
            jni::jni_str!("getSurface"),
            jni::jni_sig!("()Landroid/view/Surface;"),
            &[],
        )?
        .l()?;
    Ok((
        env.new_global_ref(&recorder)?,
        env.new_global_ref(&surface)?,
    ))
}

fn prepare(
    env: &mut Env<'_>,
    recorder: &JObject<'_>,
    audio: bool,
    size: (i32, i32),
    path: &str,
) -> JavaResult<()> {
    const MIC: i32 = 1;
    const SURFACE: i32 = 2;
    const MPEG_4: i32 = 2;
    const H264: i32 = 2;
    const AAC: i32 = 3;
    const FRAME_RATE: i32 = 30;

    let call = |scope: &mut Env<'_>, method: &JNIStr, value: i32| -> JavaResult<()> {
        scope.call_method(
            recorder,
            method,
            jni::jni_sig!("(I)V"),
            &[JValue::Int(value)],
        )?;
        Ok(())
    };
    // `MediaRecorder` wants this order.
    if audio {
        call(env, jni::jni_str!("setAudioSource"), MIC)?;
    }
    call(env, jni::jni_str!("setVideoSource"), SURFACE)?;
    call(env, jni::jni_str!("setOutputFormat"), MPEG_4)?;
    call(env, jni::jni_str!("setVideoEncoder"), H264)?;
    if audio {
        call(env, jni::jni_str!("setAudioEncoder"), AAC)?;
    }
    call(env, jni::jni_str!("setVideoFrameRate"), FRAME_RATE)?;
    env.call_method(
        recorder,
        jni::jni_str!("setVideoSize"),
        jni::jni_sig!("(II)V"),
        &[JValue::Int(size.0), JValue::Int(size.1)],
    )?;
    let path = env.new_string(path)?;
    env.call_method(
        recorder,
        jni::jni_str!("setOutputFile"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&path)],
    )?;
    run(env, recorder, jni::jni_str!("prepare"))
}
