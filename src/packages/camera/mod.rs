// Modified by the shared fork (c-noblet/gpui-mobile).

//! Camera package for camera discovery, live preview, photo/video capture,
//! and camera controls (flash, focus, exposure, zoom).
//!
//! Provides a cross-platform camera API backed by:
//! - iOS: AVFoundation (`AVCaptureSession`, `AVCaptureDevice`) via Objective-C
//! - Android: Camera2 API via JNI
//!
//! On Android the camera is released when the app is paused (HOME, a permission dialog,
//! a picker): call [`start_preview`] again to open it, and again after [`set_camera`]
//! fails. Until then the other calls are errors. A video recording is stopped, and
//! [`stop_video_recording`] returns what it had. Pictures need a running preview, and
//! none can be taken while recording.
//!
//! # Frames
//!
//! An app that reads the picture itself, to decode a code for example, calls
//! [`start_frames`] and takes [`FrameReader::latest`] from any thread, as often as it
//! likes. Only the luminance of the newest frame is kept, in memory; nothing is
//! written to disk and no sound is made. Frames stop with the preview, on a pause and
//! during a video recording, and come back with it, until [`stop_frames`].
//!
//! # Drawing over the preview
//!
//! The preview is a native view, and GPUI cannot draw above it. A viewfinder goes
//! around the view, or the app draws the frames itself as a GPUI image, with anything
//! over it. [`preview_size`] gives the shape that does not stretch the preview.
//!
//! Inspired by [camera](https://pub.dev/packages/camera).
//!
//! Feature-gated behind `camera`.

#[cfg(target_os = "android")]
mod android;
mod error;
#[cfg(any(test, target_os = "android"))]
mod geometry;
#[cfg(target_os = "ios")]
mod ios;
mod luma;

pub use error::CameraError;
pub use luma::{FrameReader, LumaFrame};

use crate::platform_view::{
    PlatformViewBounds, PlatformViewHandle, PlatformViewParams, PlatformViewRegistry,
};
use std::sync::Arc;

/// Direction the camera lens faces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "baseline")]
pub enum CameraLensDirection {
    Front,
    Back,
    External,
}

/// Resolution preset for camera capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionPreset {
    /// 352x288 on iOS, 320x240 on Android.
    Low,
    /// 480p.
    Medium,
    /// 720p.
    High,
    /// 1080p.
    VeryHigh,
    /// 2160p (4K).
    UltraHigh,
    /// Highest available resolution.
    Max,
}

/// Flash mode for photo/video capture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "baseline")]
pub enum FlashMode {
    Off,
    Auto,
    Always,
    Torch,
}

/// Exposure mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "baseline")]
pub enum ExposureMode {
    Auto,
    Locked,
}

/// Focus mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(missing_docs, reason = "baseline")]
pub enum FocusMode {
    Auto,
    Locked,
}

/// Describes a camera device available on the system.
#[derive(Debug, Clone)]
pub struct CameraDescription {
    /// Platform-specific camera identifier.
    pub name: String,
    /// Which direction the lens faces.
    pub lens_direction: CameraLensDirection,
    /// Sensor orientation in degrees (0, 90, 180, 270).
    pub sensor_orientation: i32,
}

/// Opaque handle to an active camera session.
#[derive(Debug)]
pub struct CameraHandle {
    /// Platform-specific session identifier.
    pub id: usize,
    /// Platform view handle for camera preview (set when preview is active).
    preview_handle: Option<Arc<PlatformViewHandle>>,
}

impl CameraHandle {
    /// Create a `CameraHandle` from a raw platform session id.
    pub fn from_id(id: usize) -> Self {
        Self {
            id,
            preview_handle: None,
        }
    }
}

/// The view the preview draws into, for `android::views`. UI thread only.
#[cfg(target_os = "android")]
pub(crate) fn preview_view<'local>(
    env: &mut jni::Env<'local>,
    activity: &jni::objects::JObject<'_>,
    id: u32,
) -> crate::android::java::JavaResult<jni::objects::JObject<'local>> {
    android::preview_view(env, activity, id)
}

/// iOS moved the app to the background.
#[cfg(target_os = "ios")]
pub(crate) fn app_backgrounded() {
    ios::app_backgrounded();
}

/// Android paused the app.
#[cfg(target_os = "android")]
pub(crate) fn app_paused() {
    android::app_paused();
}

/// Register the "camera_preview" platform view factory.
fn ensure_factory_registered() {
    let registry = PlatformViewRegistry::global();
    if !registry.has_factory("camera_preview") {
        #[cfg(target_os = "android")]
        {
            use crate::android::platform_view::AndroidPlatformViewFactory;
            registry.register(
                "camera_preview",
                Box::new(AndroidPlatformViewFactory::new("camera_preview")),
            );
        }
        #[cfg(target_os = "ios")]
        {
            use crate::ios::platform_view::IosPlatformViewFactory;
            registry.register(
                "camera_preview",
                Box::new(IosPlatformViewFactory::new("camera_preview")),
            );
        }
    }
}

/// Get the raw AVCaptureSession pointer for a given session ID (iOS only).
///
/// Used by `IosPlatformView` to create `AVCaptureVideoPreviewLayer`.
#[cfg(target_os = "ios")]
pub fn ios_get_session(id: usize) -> Option<*mut objc2::runtime::AnyObject> {
    ios::get_session_ptr(id)
}

/// Result of a photo capture.
#[derive(Debug, Clone)]
pub struct CapturedImage {
    /// Absolute file path to the captured JPEG.
    pub path: String,
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
}

/// Result of a video recording.
#[derive(Debug, Clone)]
pub struct RecordedVideo {
    /// Absolute file path to the recorded video.
    pub path: String,
}

// ── Top-level functions ─────────────────────────────────────────────────────

/// List all available cameras on the device.
pub fn available_cameras() -> Result<Vec<CameraDescription>, String> {
    #[cfg(target_os = "ios")]
    {
        ios::available_cameras()
    }
    #[cfg(target_os = "android")]
    {
        android::available_cameras()
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        Err("camera is only available on iOS and Android".into())
    }
}

/// Create and initialize a camera session.
pub fn create_camera(
    camera: &CameraDescription,
    resolution: ResolutionPreset,
    enable_audio: bool,
) -> Result<CameraHandle, CameraError> {
    #[cfg(target_os = "ios")]
    {
        ios::check_access(&camera.name)?;
        let id = ios::create_camera(camera, resolution, enable_audio)?;
        Ok(CameraHandle::from_id(id))
    }
    #[cfg(target_os = "android")]
    {
        android::create_camera(camera, resolution, enable_audio).map(CameraHandle::from_id)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (camera, resolution, enable_audio);
        Err(CameraError::Unsupported)
    }
}

/// Start the camera preview (creates a native preview platform view). After a pause
/// it opens the camera again, and brings the frames back if they were asked for.
pub fn start_preview(handle: &mut CameraHandle) -> Result<(), CameraError> {
    // Dispose existing preview if any
    stop_preview(handle)?;

    // Before the camera is opened for a preview that could not be shown.
    #[cfg(target_os = "android")]
    crate::android::views::check_enabled()?;
    #[cfg(target_os = "android")]
    android::reopen(handle)?;

    ensure_factory_registered();

    let mut creation_params = std::collections::HashMap::new();
    creation_params.insert("session_id".to_string(), handle.id.to_string());

    let params = PlatformViewParams {
        bounds: PlatformViewBounds::default(),
        creation_params,
    };

    let pv_handle = PlatformViewRegistry::global().create_view("camera_preview", params)?;
    handle.preview_handle = Some(Arc::new(pv_handle));
    #[cfg(target_os = "ios")]
    ios::start_session(handle.id)?;
    Ok(())
}

/// Hand out the luminance of the preview's frames, see [`frames`]. Off until this is
/// called; it can be called before or after [`start_preview`], and holds until
/// [`stop_frames`]. A running preview is set up again, which may blink.
///
/// `max_size` is the largest frame wanted, in either order of width and height. On
/// Android the camera's largest size inside it with the preview's aspect ratio is
/// used; without one, the largest inside it of any shape, and if the camera has
/// nothing that small, its smallest. It is never more than the screen or 1920x1080,
/// and the preview is held to that too while frames are on. On iOS the frames of the
/// preset are thinned out by a whole factor until they fit.
pub fn start_frames(handle: &CameraHandle, max_size: (u32, u32)) -> Result<(), CameraError> {
    if max_size.0 == 0 || max_size.1 == 0 {
        return Err(CameraError::Other("the frame size is empty".into()));
    }
    #[cfg(target_os = "ios")]
    {
        ios::start_frames(handle, max_size)
    }
    #[cfg(target_os = "android")]
    {
        android::set_frames(handle, Some(max_size))
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err(CameraError::Unsupported)
    }
}

/// Stop the frames started by [`start_frames`].
pub fn stop_frames(handle: &CameraHandle) -> Result<(), CameraError> {
    #[cfg(target_os = "ios")]
    {
        ios::stop_frames(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::set_frames(handle, None)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err(CameraError::Unsupported)
    }
}

/// The frames of this camera. The reader is cheap, may be sent to any thread and may
/// outlive the handle; it is empty while no frames come in.
pub fn frames(handle: &CameraHandle) -> FrameReader {
    #[cfg(target_os = "ios")]
    {
        ios::frames(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::frames(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        FrameReader::default()
    }
}

/// Width and height of the preview as seen upright on the screen now, so in portrait
/// the width is usually the smaller. Give the view this aspect ratio. Ask again when
/// the screen turns, and after [`start_frames`].
pub fn preview_size(handle: &CameraHandle) -> Result<(u32, u32), CameraError> {
    #[cfg(target_os = "ios")]
    {
        ios::preview_size(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::preview_size(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err(CameraError::Unsupported)
    }
}

/// Whether the camera of `handle` is open and working, and why not: released by a
/// pause, taken by another app, turned off, or refusing to set up the preview. On iOS
/// it only says whether the handle is alive and the permission still granted.
pub fn check(handle: &CameraHandle) -> Result<(), CameraError> {
    #[cfg(target_os = "ios")]
    {
        ios::check(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::check(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err(CameraError::Unsupported)
    }
}

/// Stop the camera preview.
pub fn stop_preview(handle: &mut CameraHandle) -> Result<(), String> {
    if let Some(pv) = handle.preview_handle.take() {
        pv.dispose();
    }
    #[cfg(target_os = "ios")]
    {
        ios::stop_preview_session(handle)?;
    }
    #[cfg(target_os = "android")]
    {
        android::stop_preview_session(handle)?;
    }
    Ok(())
}

/// Get the platform view handle for the camera preview.
///
/// Returns `None` if the preview is not active.
pub fn preview_platform_view_handle(handle: &CameraHandle) -> Option<Arc<PlatformViewHandle>> {
    handle.preview_handle.clone()
}

/// Capture a still photo, save to temp dir, return path + dimensions.
pub fn take_picture(handle: &CameraHandle) -> Result<CapturedImage, String> {
    #[cfg(target_os = "ios")]
    {
        ios::take_picture(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::take_picture(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err("camera is only available on iOS and Android".into())
    }
}

/// Start recording video.
pub fn start_video_recording(handle: &CameraHandle) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    {
        ios::start_video_recording(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::start_video_recording(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err("camera is only available on iOS and Android".into())
    }
}

/// Stop recording video and return the recorded file.
pub fn stop_video_recording(handle: &CameraHandle) -> Result<RecordedVideo, String> {
    #[cfg(target_os = "ios")]
    {
        ios::stop_video_recording(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::stop_video_recording(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err("camera is only available on iOS and Android".into())
    }
}

/// Set flash mode.
pub fn set_flash_mode(handle: &CameraHandle, mode: FlashMode) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    {
        ios::set_flash_mode(handle, mode)
    }
    #[cfg(target_os = "android")]
    {
        android::set_flash_mode(handle, mode)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (handle, mode);
        Err("camera is only available on iOS and Android".into())
    }
}

/// Set focus mode.
pub fn set_focus_mode(handle: &CameraHandle, mode: FocusMode) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    {
        ios::set_focus_mode(handle, mode)
    }
    #[cfg(target_os = "android")]
    {
        android::set_focus_mode(handle, mode)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (handle, mode);
        Err("camera is only available on iOS and Android".into())
    }
}

/// Set exposure mode.
pub fn set_exposure_mode(handle: &CameraHandle, mode: ExposureMode) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    {
        ios::set_exposure_mode(handle, mode)
    }
    #[cfg(target_os = "android")]
    {
        android::set_exposure_mode(handle, mode)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (handle, mode);
        Err("camera is only available on iOS and Android".into())
    }
}

/// Get the minimum zoom level.
pub fn get_min_zoom(handle: &CameraHandle) -> Result<f64, String> {
    #[cfg(target_os = "ios")]
    {
        ios::get_min_zoom(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::get_min_zoom(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err("camera is only available on iOS and Android".into())
    }
}

/// Get the maximum zoom level.
pub fn get_max_zoom(handle: &CameraHandle) -> Result<f64, String> {
    #[cfg(target_os = "ios")]
    {
        ios::get_max_zoom(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::get_max_zoom(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err("camera is only available on iOS and Android".into())
    }
}

/// Set zoom level (clamped to min/max range).
pub fn set_zoom(handle: &CameraHandle, zoom: f64) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    {
        ios::set_zoom(handle, zoom)
    }
    #[cfg(target_os = "android")]
    {
        android::set_zoom(handle, zoom)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (handle, zoom);
        Err("camera is only available on iOS and Android".into())
    }
}

/// Switch to a different camera (e.g. front <-> back).
pub fn set_camera(handle: &CameraHandle, camera: &CameraDescription) -> Result<(), String> {
    #[cfg(target_os = "ios")]
    {
        ios::set_camera(handle, camera)
    }
    #[cfg(target_os = "android")]
    {
        android::set_camera(handle, camera)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (handle, camera);
        Err("camera is only available on iOS and Android".into())
    }
}

/// Release camera resources.
pub fn dispose(mut handle: CameraHandle) -> Result<(), String> {
    // Dispose preview platform view first
    if let Some(pv) = handle.preview_handle.take() {
        pv.dispose();
    }
    #[cfg(target_os = "ios")]
    {
        ios::dispose(handle)
    }
    #[cfg(target_os = "android")]
    {
        android::dispose(handle)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = handle;
        Err("camera is only available on iOS and Android".into())
    }
}
