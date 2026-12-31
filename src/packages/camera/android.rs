// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Camera2, and `MediaRecorder` for video.
//!
//! The camera is released when the app is paused; `start_preview` opens it again.
//! The camera answers on a thread of its own, so no call waits on the UI thread or on
//! GPUI's. A lock is never held while waiting for an answer.

mod camera2;
mod frames;
mod state;

use super::luma;
use super::{
    CameraDescription, CameraError, CameraHandle, CapturedImage, ExposureMode, FlashMode,
    FocusMode, FrameReader, RecordedVideo, ResolutionPreset,
};
use crate::android::java::{self, JavaResult};
use camera2::{Info, TEMPLATE_STILL};
use jni::Env;
use jni::objects::JObject;
use jni::refs::Global;
use parking_lot::Mutex;
use state::{Camera, PAUSES, RELEASED, Recorder, Settings, State};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const OPEN_TIMEOUT: Duration = Duration::from_secs(5);
const SESSION_TIMEOUT: Duration = Duration::from_secs(5);
const PICTURE_TIMEOUT: Duration = Duration::from_secs(10);
const PICTURE_POLL: Duration = Duration::from_millis(20);

type Opened = Result<Global<JObject<'static>>, CameraError>;

static CAMERAS: Mutex<(u32, BTreeMap<u32, Arc<Camera>>)> = Mutex::new((1, BTreeMap::new()));
/// The `openCamera` calls still waiting for their answer, by token.
static OPENING: Mutex<BTreeMap<u64, mpsc::Sender<Opened>>> = Mutex::new(BTreeMap::new());
static TOKENS: AtomicU64 = AtomicU64::new(1);

fn token() -> u64 {
    TOKENS.fetch_add(1, Ordering::Relaxed)
}

fn get(id: usize) -> Result<Arc<Camera>, String> {
    let camera = u32::try_from(id)
        .ok()
        .and_then(|id| CAMERAS.lock().1.get(&id).cloned());
    camera.ok_or_else(|| "the camera is disposed".into())
}

fn all() -> Vec<Arc<Camera>> {
    CAMERAS.lock().1.values().cloned().collect()
}

/// Runs `f` on the state of the camera.
fn with<T>(
    camera: &Camera,
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>, &mut State) -> JavaResult<T>,
) -> Result<T, String> {
    java::call(|env, activity| f(env, activity, &mut camera.state.lock()))
}

pub(super) fn preview_view<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
    id: u32,
) -> JavaResult<JObject<'local>> {
    camera2::preview_view(env, activity, id)
}

pub(super) fn available_cameras() -> Result<Vec<CameraDescription>, String> {
    java::call(camera2::cameras)
}

/// Says which of the usual reasons would stop `name` from opening.
fn check_access(name: &str) -> Result<(), CameraError> {
    let (allowed, cameras) = java::call(|env, activity| {
        let allowed = java::has_permission(env, activity, "android.permission.CAMERA")?;
        Ok((allowed, camera2::cameras(env, activity)?))
    })?;
    if !allowed {
        return Err(CameraError::PermissionDenied);
    }
    match cameras.iter().any(|camera| camera.name == name) {
        true => Ok(()),
        false => Err(CameraError::NoCamera),
    }
}

/// Opens the device `name` and waits for it.
fn open(camera: &Camera, name: &str) -> Result<(), CameraError> {
    check_access(name)?;
    let preset = camera.state.lock().preset;
    let pauses = PAUSES.load(Ordering::Acquire);
    let token = token();
    let (sender, receiver) = mpsc::channel();

    let (info, handler) = java::call(|env, activity| {
        let info = camera2::info(env, activity, name, preset)?;
        let handler = camera2::handler(env)?;
        OPENING.lock().insert(token, sender);
        camera2::open(env, activity, name, token, &handler)?;
        Ok((info, handler))
    })
    .map_err(|error| {
        OPENING.lock().remove(&token);
        CameraError::from_exception(error)
    })?;

    let answer = receiver.recv_timeout(OPEN_TIMEOUT);
    OPENING.lock().remove(&token);
    let device = answer.map_err(|_| CameraError::Other("the camera did not answer".into()))??;

    let kept = with(camera, |env, activity, state| {
        let device = state::Device {
            object: device,
            reader: Arc::new(camera2::photo_reader(env, info.photo)?),
            handler,
            token,
        };
        if state.disposed || PAUSES.load(Ordering::Acquire) != pauses {
            device.close(env);
            return Ok(false);
        }
        state.name = name.into();
        state.info = Some(info);
        state.settings = Settings::default();
        state.lost = None;
        // Another call may have opened it meanwhile.
        if let Some(earlier) = state.device.replace(device) {
            earlier.close(env);
        }
        state.plan_frames(env, activity)?;
        Ok(true)
    })?;
    match kept {
        true => Ok(()),
        false => Err(CameraError::Released),
    }
}

pub(super) fn create_camera(
    description: &CameraDescription,
    resolution: ResolutionPreset,
    enable_audio: bool,
) -> Result<usize, CameraError> {
    let camera = Arc::new(Camera::new(resolution, enable_audio));
    let id = {
        let mut cameras = CAMERAS.lock();
        let id = cameras.0;
        cameras.0 = id.wrapping_add(1);
        cameras.1.insert(id, camera.clone());
        id
    };
    if let Err(error) = open(&camera, &description.name) {
        CAMERAS.lock().1.remove(&id);
        return Err(error);
    }
    Ok(usize::try_from(id).map_err(|error| error.to_string())?)
}

/// Opens the camera again if a pause or Android released it.
pub(super) fn reopen(handle: &CameraHandle) -> Result<(), CameraError> {
    let camera = get(handle.id)?;
    let name = {
        let state = camera.state.lock();
        state.device.is_none().then(|| state.name.clone())
    };
    match name {
        Some(name) => open(&camera, &name),
        None => Ok(()),
    }
}

pub(super) fn set_camera(
    handle: &CameraHandle,
    description: &CameraDescription,
) -> Result<(), String> {
    let camera = get(handle.id)?;
    with(&camera, |env, _, state| {
        if state.recorder.is_some() {
            return Err("stop the recording before switching camera".into());
        }
        // Many phones only open one camera at a time.
        state.release(env);
        Ok(())
    })?;
    open(&camera, &description.name)?;
    with(&camera, |env, activity, state| {
        state.start_session(env, activity, &camera.frames)
    })
}

/// Starts or stops the frames: `wanted` is the largest size, `None` for no frames.
pub(super) fn set_frames(
    handle: &CameraHandle,
    wanted: Option<(u32, u32)>,
) -> Result<(), CameraError> {
    let side = |side: u32| i32::try_from(side).unwrap_or(i32::MAX);
    let wanted = wanted.map(|(width, height)| (side(width), side(height)));
    let camera = get(handle.id)?;
    // A new session would drop a picture being taken.
    let _no_picture = camera.capture.lock();
    let old = camera.state.lock().wanted;
    if old == wanted {
        return Ok(());
    }
    let change = |largest| {
        with(&camera, |env, activity, state| {
            state.wanted = largest;
            if state.device.is_none() {
                return Ok(());
            }
            state.plan_frames(env, activity)?;
            // A recording gets no frames; they come with the session after it.
            match (&state.preview, &state.recorder) {
                (Some(_), None) => state.start_session(env, activity, &camera.frames),
                _ => Ok(()),
            }
        })
    };
    change(wanted).map_err(|error| {
        if let Err(restore) = change(old) {
            log::warn!("camera: {restore}");
        }
        CameraError::Other(error)
    })
}

pub(super) fn frames(handle: &CameraHandle) -> FrameReader {
    get(handle.id).map_or_else(|_| FrameReader::default(), |camera| camera.frames.clone())
}

pub(super) fn preview_size(handle: &CameraHandle) -> Result<(u32, u32), CameraError> {
    let camera = get(handle.id)?;
    let degrees = java::call(frames::display_degrees)?;
    let state = camera.state.lock();
    let info = state.open_info().map_err(|_| CameraError::Released)?;
    let (width, height) = state.preview_size(&info);
    let (width, height) = (width.unsigned_abs(), height.unsigned_abs());
    Ok(
        match luma::upright(info.orientation, degrees, info.front) % 180 {
            0 => (width, height),
            _ => (height, width),
        },
    )
}

pub(super) fn check(handle: &CameraHandle) -> Result<(), CameraError> {
    let camera = get(handle.id)?;
    let state = camera.state.lock();
    if state.device.is_none() {
        return Err(state.lost.clone().unwrap_or(CameraError::Released));
    }
    match &state.failure {
        Some(failure) => Err(CameraError::Other(failure.clone())),
        None => Ok(()),
    }
}

pub(super) fn stop_preview_session(handle: &CameraHandle) -> Result<(), String> {
    let camera = get(handle.id)?;
    with(&camera, |env, activity, state| {
        state.preview = None;
        match state.device {
            Some(_) => state.start_session(env, activity, &camera.frames),
            None => Ok(()),
        }
    })
}

pub(super) fn take_picture(handle: &CameraHandle) -> Result<CapturedImage, String> {
    let camera = get(handle.id)?;
    let _one_at_a_time = camera.capture.lock();

    let (reader, path) = with(&camera, |env, activity, state| {
        let info = state.open_info()?;
        if state.recorder.is_some() {
            return Err("stop the recording before taking a picture".into());
        }
        if state.preview.is_none() {
            return Err("start the preview first".into());
        }
        let (Some(device), Some(session)) = (&state.device, &state.session) else {
            let why = state.failure.clone();
            return Err(why
                .unwrap_or_else(|| "the preview is not ready yet".into())
                .into());
        };
        let reader = device.reader.clone();
        // A picture that came after its call gave up would be taken for this one.
        camera2::take_image(env, &reader)?;
        let surface = camera2::reader_surface(env, &reader)?;
        let settings = state.settings.request(&info, TEMPLATE_STILL);
        let request = camera2::request(env, &device.object, &[&surface], &settings)?;
        camera2::submit(
            env,
            session,
            jni::jni_str!("capture"),
            &request,
            &device.handler,
        )?;
        let path = java::cache_dir(env, activity)?.join(format!("photo_{}.jpg", unique()));
        Ok((reader, path.display().to_string()))
    })?;

    let started = Instant::now();
    loop {
        let image = java::call(|env, _| camera2::take_image(env, &reader))?;
        if let Some((bytes, width, height)) = image {
            std::fs::write(&path, bytes).map_err(|error| error.to_string())?;
            return Ok(CapturedImage {
                path,
                width: u32::try_from(width).unwrap_or(0),
                height: u32::try_from(height).unwrap_or(0),
            });
        }
        if started.elapsed() > PICTURE_TIMEOUT {
            return Err("the camera took no picture".into());
        }
        std::thread::sleep(PICTURE_POLL);
    }
}

/// A part of a file name no earlier file of this app has.
fn unique() -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_millis());
    format!("{now}_{}", token())
}

pub(super) fn start_video_recording(handle: &CameraHandle) -> Result<(), String> {
    let camera = get(handle.id)?;
    let (sender, receiver) = mpsc::channel();

    with(&camera, |env, activity, state| {
        let info = state.open_info()?;
        if state.recorder.is_some() {
            return Err("already recording".into());
        }
        let path = java::cache_dir(env, activity)?.join(format!("video_{}.mp4", unique()));
        let path = path.display().to_string();
        let (object, surface) = camera2::recorder(env, state.audio, info.video, &path)?;
        state.finished = None;
        state.recorder = Some(Recorder {
            object,
            surface,
            path,
            started: false,
        });
        state.waiter = Some(sender);
        state.start_session(env, activity, &camera.frames)
    })
    .inspect_err(|_| abandon_recording(&camera))?;

    let configured = receiver
        .recv_timeout(SESSION_TIMEOUT)
        .unwrap_or_else(|_| Err("the camera did not start the recording".into()));
    let started = configured.and_then(|()| {
        with(&camera, |env, _, state| {
            let recorder = state.recorder.as_mut().ok_or(RELEASED)?;
            camera2::run(env, &recorder.object, jni::jni_str!("start"))?;
            recorder.started = true;
            Ok(())
        })
    });
    started.inspect_err(|_| abandon_recording(&camera))
}

/// Drops a recorder that never started and goes back to the preview.
fn abandon_recording(camera: &Camera) {
    let restored = with(camera, |env, activity, state| {
        state.waiter = None;
        match state.recorder.take_if(|recorder| !recorder.started) {
            Some(recorder) => {
                recorder.discard(env);
                state.start_session(env, activity, &camera.frames)
            }
            None => Ok(()),
        }
    });
    if let Err(error) = restored {
        log::warn!("camera: {error}");
    }
}

pub(super) fn stop_video_recording(handle: &CameraHandle) -> Result<RecordedVideo, String> {
    let camera = get(handle.id)?;
    let path = with(&camera, |env, activity, state| {
        let Some(recorder) = state.recorder.take_if(|recorder| recorder.started) else {
            // What the recording gave before the camera was released.
            return Ok(state.finished.take().ok_or("not recording")??);
        };
        let path = recorder.finish(env);
        if let Err(error) = state.start_session(env, activity, &camera.frames) {
            state.failure = java::in_frame(env, |_| Err::<(), _>(error)).err();
        }
        Ok(path?)
    })?;
    Ok(RecordedVideo { path })
}

/// Changes a setting and applies it; the old value stays if the camera refuses.
fn change(
    handle: &CameraHandle,
    check: impl FnOnce(&State, &Info) -> Result<(), &'static str>,
    change: impl FnOnce(&mut Settings),
    trigger_focus: bool,
) -> Result<(), String> {
    with(&*get(handle.id)?, |env, _, state| {
        let info = state.open_info()?;
        check(state, &info)?;
        let old = state.settings;
        change(&mut state.settings);
        let applied = state.apply(env, trigger_focus);
        if applied.is_err() {
            state.settings = old;
        }
        applied
    })
}

pub(super) fn set_flash_mode(handle: &CameraHandle, mode: FlashMode) -> Result<(), String> {
    change(
        handle,
        |_, info| match mode != FlashMode::Off && !info.flash {
            true => Err("this camera has no flash"),
            false => Ok(()),
        },
        |settings| settings.flash = mode,
        false,
    )
}

pub(super) fn set_focus_mode(handle: &CameraHandle, mode: FocusMode) -> Result<(), String> {
    let lock = mode == FocusMode::Locked;
    change(
        handle,
        |state, info| match lock {
            true if !info.autofocus => Err("this camera cannot lock its focus"),
            true if state.session.is_none() => Err("start the preview first"),
            true | false => Ok(()),
        },
        |settings| settings.focus = mode,
        lock,
    )
}

pub(super) fn set_exposure_mode(handle: &CameraHandle, mode: ExposureMode) -> Result<(), String> {
    change(
        handle,
        |state, info| match mode == ExposureMode::Locked {
            true if !info.exposure_lock => Err("this camera cannot lock its exposure"),
            true if state.session.is_none() => Err("start the preview first"),
            true | false => Ok(()),
        },
        |settings| settings.exposure = mode,
        false,
    )
}

pub(super) fn get_min_zoom(handle: &CameraHandle) -> Result<f64, String> {
    get(handle.id)?.state.lock().open_info()?;
    Ok(1.0)
}

pub(super) fn get_max_zoom(handle: &CameraHandle) -> Result<f64, String> {
    let info = get(handle.id)?.state.lock().open_info()?;
    Ok(f64::from(info.max_zoom))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a zoom level is small and clamped"
)]
pub(super) fn set_zoom(handle: &CameraHandle, zoom: f64) -> Result<(), String> {
    let max = get_max_zoom(handle)?;
    let zoom = zoom.clamp(1.0, max.max(1.0)) as f32;
    change(
        handle,
        |_, _| Ok(()),
        |settings| settings.zoom = zoom,
        false,
    )
}

pub(super) fn dispose(handle: CameraHandle) -> Result<(), String> {
    let camera = get(handle.id)?;
    if let Ok(id) = u32::try_from(handle.id) {
        CAMERAS.lock().1.remove(&id);
    }
    with(&camera, |env, _, state| {
        state.disposed = true;
        state.preview = None;
        state.release(env);
        Ok(())
    })
}

/// Android paused the app: every camera is given back.
pub(super) fn app_paused() {
    PAUSES.fetch_add(1, Ordering::AcqRel);
    for camera in all() {
        let released = with(&camera, |env, _, state| {
            state.release(env);
            Ok(())
        });
        if let Err(error) = released {
            log::warn!("camera: {error}");
        }
    }
}

/// Runs what a Java callback brought, on the thread that called it.
fn on_callback(f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<()>) {
    if let Err(error) = java::call(f) {
        log::warn!("camera: {error}");
    }
}

/// `GpuiCameraDevice`: the camera opened (`error` 0), or was lost.
///
/// # Safety
/// Called by JNI with a live `CameraDevice`.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiCameraDevice_nativeDevice(
    _env: *mut c_void,
    _callback: *mut c_void,
    token: i64,
    device: *mut c_void,
    error: i32,
) {
    let token = token.cast_unsigned();
    on_callback(|env, _| {
        // SAFETY: JNI hands a live local reference for the length of the call.
        let device = unsafe { JObject::from_raw(env, device.cast()) };
        let opening = OPENING.lock().remove(&token);
        if let (0, Some(opening)) = (error, &opening) {
            // A receiver that gave up leaves the device to the close below.
            if opening.send(Ok(env.new_global_ref(&device)?)).is_ok() {
                return Ok(());
            }
        }
        camera2::run(env, &device, jni::jni_str!("close"))?;
        if let Some(opening) = opening {
            // No one waits after a timeout.
            let _ = opening.send(Err(CameraError::from_device(error)));
            return Ok(());
        }
        for camera in all() {
            let mut state = camera.state.lock();
            if state
                .device
                .as_ref()
                .is_some_and(|open| open.token == token)
            {
                state.lost = Some(CameraError::from_device(error));
                state.release(env);
            }
        }
        Ok(())
    });
}

/// `GpuiCameraSession`: a session is ready, or could not be made.
///
/// # Safety
/// Called by JNI with a live `CameraCaptureSession`.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiCameraSession_nativeSession(
    _env: *mut c_void,
    _callback: *mut c_void,
    token: i64,
    session: *mut c_void,
    configured: jni::sys::jboolean,
) {
    let token = token.cast_unsigned();
    on_callback(|env, _| {
        // SAFETY: JNI hands a live local reference for the length of the call.
        let session = unsafe { JObject::from_raw(env, session.cast()) };
        for camera in all() {
            let mut state = camera.state.lock();
            if state.session_token == token {
                state.session_ready(env, &session, configured);
                return Ok(());
            }
        }
        // A newer session, a release or a dispose overtook this one.
        camera2::run(env, &session, jni::jni_str!("close"))
    });
}

/// `GpuiCameraPreview`: the texture of a preview came or went.
///
/// # Safety
/// Called by JNI on the UI thread with a live `SurfaceTexture`.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiCameraPreview_nativeTexture(
    _env: *mut c_void,
    _listener: *mut c_void,
    id: i32,
    texture: *mut c_void,
    available: jni::sys::jboolean,
) {
    // A disposed camera has nothing left to draw.
    let Ok(camera) = usize::try_from(id).map_err(|_| String::new()).and_then(get) else {
        return;
    };
    on_callback(|env, activity| {
        // SAFETY: JNI hands a live local reference for the length of the call.
        let texture = unsafe { JObject::from_raw(env, texture.cast()) };
        let mut state = camera.state.lock();
        if available {
            // A new view is not turned yet.
            *camera.turned.lock() = None;
            state.preview = Some(state::Preview {
                surface: camera2::surface(env, &texture)?,
                texture: env.new_global_ref(&texture)?,
            });
        } else {
            // The view of an earlier preview may go after the new one came.
            let shown = match &state.preview {
                Some(preview) => env.is_same_object(&preview.texture, &texture)?,
                None => false,
            };
            if !shown {
                return Ok(());
            }
            state.preview = None;
        }
        match state.device {
            Some(_) => state.start_session(env, activity, &camera.frames),
            None => Ok(()),
        }
    });
}

/// `GpuiCameraPreview`: the preview drew a frame, or its size changed.
///
/// # Safety
/// Called by JNI on the UI thread with a live `TextureView`.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiCameraPreview_nativeTurn(
    _env: *mut c_void,
    _listener: *mut c_void,
    id: i32,
    view: *mut c_void,
) {
    let Ok(camera) = usize::try_from(id).map_err(|_| String::new()).and_then(get) else {
        return;
    };
    on_callback(|env, activity| {
        // SAFETY: JNI hands a live local reference for the length of the call.
        let view = unsafe { JObject::from_raw(env, view.cast()) };
        let degrees = frames::display_degrees(env, activity)?;
        camera2::turn_view(env, &view, degrees, &mut camera.turned.lock())
    });
}
