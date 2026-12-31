//! What one camera holds, and the capture session that follows from it.

use super::super::geometry;
use super::super::{CameraError, FrameReader};
use super::super::{ExposureMode, FlashMode, FocusMode, ResolutionPreset};
use super::camera2::{self, Info, Request, TEMPLATE_PREVIEW, TEMPLATE_RECORD};
use super::frames::{self, Feed, Sizes};
use crate::android::java::{self, JavaResult};
use jni::Env;
use jni::objects::JObject;
use jni::refs::Global;
use jni::strings::JNIStr;
use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::mpsc;

pub(super) const RELEASED: &str = "the camera was released (the app was paused, or Android took it \
                                   away): start the preview again";

/// How many times the app was paused, to close a camera that opens across a pause.
pub(super) static PAUSES: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy)]
pub(super) struct Settings {
    pub(super) flash: FlashMode,
    pub(super) focus: FocusMode,
    pub(super) exposure: ExposureMode,
    pub(super) zoom: f32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            flash: FlashMode::Off,
            focus: FocusMode::Auto,
            exposure: ExposureMode::Auto,
            zoom: 1.0,
        }
    }
}

impl Settings {
    pub(super) fn request(&self, info: &Info, template: i32) -> Request {
        // `CONTROL_AE_MODE_*` and `FLASH_MODE_*`.
        let (ae_mode, flash_mode) = match self.flash {
            FlashMode::Off => (1, 0),
            FlashMode::Auto => (2, 0),
            FlashMode::Always => (3, 0),
            FlashMode::Torch => (1, 2),
        };
        let af_mode = match self.focus {
            FocusMode::Locked => geometry::AF_AUTO,
            FocusMode::Auto => geometry::focus_mode(info.af_modes, template == TEMPLATE_RECORD),
        };
        Request {
            template,
            af_mode,
            af_trigger: false,
            ae_mode,
            flash_mode,
            ae_lock: self.exposure == ExposureMode::Locked,
            crop: geometry::crop(info.sensor, self.zoom),
        }
    }
}

pub(super) struct Device {
    pub(super) object: Global<JObject<'static>>,
    pub(super) reader: Arc<Global<JObject<'static>>>,
    pub(super) handler: Arc<Global<JObject<'static>>>,
    pub(super) token: u64,
}

/// Calls `method` while letting go: a failure has nothing left to stop.
fn let_go(env: &mut Env<'_>, object: &JObject<'_>, method: &JNIStr) {
    if let Err(error) = java::in_frame(env, |env| camera2::run(env, object, method)) {
        log::debug!("camera: {error}");
    }
}

impl Device {
    pub(super) fn close(self, env: &mut Env<'_>) {
        let_go(env, &self.object, jni::jni_str!("close"));
        let_go(env, &self.reader, jni::jni_str!("close"));
    }
}

pub(super) struct Preview {
    pub(super) texture: Global<JObject<'static>>,
    pub(super) surface: Global<JObject<'static>>,
}

pub(super) struct Recorder {
    pub(super) object: Global<JObject<'static>>,
    pub(super) surface: Global<JObject<'static>>,
    pub(super) path: String,
    pub(super) started: bool,
}

impl Recorder {
    /// Stops and releases; the path of the video, or why there is none.
    pub(super) fn finish(self, env: &mut Env<'_>) -> Result<String, String> {
        let stopped = java::in_frame(env, |env| {
            camera2::run(env, &self.object, jni::jni_str!("stop"))
        });
        let_go(env, &self.object, jni::jni_str!("release"));
        match stopped {
            Ok(()) => Ok(self.path),
            Err(error) => {
                // A recording with no frame leaves an unreadable file.
                let _ = std::fs::remove_file(&self.path);
                Err(error)
            }
        }
    }

    /// Releases a recorder that never started.
    pub(super) fn discard(self, env: &mut Env<'_>) {
        let_go(env, &self.object, jni::jni_str!("release"));
        let _ = std::fs::remove_file(&self.path);
    }
}

pub(super) struct State {
    pub(super) name: String,
    pub(super) preset: ResolutionPreset,
    pub(super) audio: bool,
    pub(super) info: Option<Info>,
    pub(super) settings: Settings,
    pub(super) device: Option<Device>,
    pub(super) preview: Option<Preview>,
    pub(super) session: Option<Global<JObject<'static>>>,
    /// The token of the session asked for last; an older answer is dropped.
    pub(super) session_token: u64,
    pub(super) waiter: Option<mpsc::Sender<Result<(), String>>>,
    /// Why there is no session, when the camera refused one.
    pub(super) failure: Option<String>,
    pub(super) recorder: Option<Recorder>,
    /// What a recording gave when the camera was released under it.
    pub(super) finished: Option<Result<String, String>>,
    pub(super) disposed: bool,
    /// The largest frame the app asked for, while it wants frames.
    pub(super) wanted: Option<(i32, i32)>,
    /// The sizes that follow from `wanted` on the open camera.
    pub(super) sizes: Option<Sizes>,
    pub(super) feed: Option<Feed>,
    /// Why Android took the camera away.
    pub(super) lost: Option<CameraError>,
}

pub(super) struct Camera {
    pub(super) state: Mutex<State>,
    /// One picture at a time: they share the reader.
    pub(super) capture: Mutex<()>,
    pub(super) frames: FrameReader,
    /// How the preview view was last turned; not in `state`, the UI thread asks often.
    pub(super) turned: Mutex<Option<(i32, i32, i32)>>,
}

impl Camera {
    pub(super) fn new(preset: ResolutionPreset, audio: bool) -> Self {
        Self {
            state: Mutex::new(State {
                name: String::new(),
                preset,
                audio,
                info: None,
                settings: Settings::default(),
                device: None,
                preview: None,
                session: None,
                session_token: 0,
                waiter: None,
                failure: None,
                recorder: None,
                finished: None,
                disposed: false,
                wanted: None,
                sizes: None,
                feed: None,
                lost: None,
            }),
            capture: Mutex::new(()),
            frames: FrameReader::default(),
            turned: Mutex::new(None),
        }
    }
}

impl State {
    /// What the camera can do, or why it cannot be used now.
    pub(super) fn open_info(&self) -> Result<Info, &'static str> {
        self.device.as_ref().and(self.info).ok_or(RELEASED)
    }

    /// The surfaces the repeating request draws into.
    fn targets(&self) -> Vec<&JObject<'static>> {
        let preview = self.preview.as_ref().map(|preview| &*preview.surface);
        let recorder = self.recorder.as_ref().map(|recorder| &*recorder.surface);
        let feed = self.feed.as_ref().map(|feed| &*feed.surface);
        preview.into_iter().chain(recorder).chain(feed).collect()
    }

    /// Works out the sizes for the frames wanted, if any, of the open camera.
    pub(super) fn plan_frames(
        &mut self,
        env: &mut Env<'_>,
        activity: &JObject<'_>,
    ) -> JavaResult<()> {
        self.sizes = None;
        if let (Some(wanted), Some(info)) = (self.wanted, self.info) {
            let sizes = frames::sizes(env, activity, &self.name, info.preview, wanted)?;
            self.sizes = Some(sizes);
        }
        Ok(())
    }

    /// The size of the preview's buffers.
    pub(super) fn preview_size(&self, info: &Info) -> (i32, i32) {
        self.sizes.map_or(info.preview, |sizes| sizes.preview)
    }

    fn close_feed(&mut self, env: &mut Env<'_>) {
        if let Some(feed) = self.feed.take() {
            feed.close(env);
        }
    }

    /// Replaces the session by one over the surfaces there are now.
    pub(super) fn start_session(
        &mut self,
        env: &mut Env<'_>,
        activity: &JObject<'_>,
        frames: &FrameReader,
    ) -> JavaResult<()> {
        self.close_feed(env);
        let info = self.open_info()?;
        if let Some(session) = self.session.take() {
            let_go(env, &session, jni::jni_str!("close"));
        }
        self.failure = None;
        self.session_token = super::token();
        if self.preview.is_none() && self.recorder.is_none() {
            return Ok(());
        }
        let size = self.preview_size(&info);
        let Some(device) = &self.device else {
            return Err(RELEASED.into());
        };
        if let Some(preview) = &self.preview {
            camera2::set_buffer_size(env, &preview.texture, size)?;
        }
        // Not while recording: three outputs are all a session is sure to take.
        if let (Some(sizes), Some(_), None) = (self.sizes, &self.preview, &self.recorder) {
            self.feed = Some(Feed::open(
                env,
                activity,
                sizes.frame,
                &device.handler,
                frames,
                (info.orientation, info.front),
            )?);
        }
        let mut surfaces = self.targets();
        let photo;
        // A recording session takes no pictures: not every camera offers three outputs.
        if self.recorder.is_none() {
            photo = camera2::reader_surface(env, &device.reader)?;
            surfaces.push(&photo);
        }
        camera2::create_session(
            env,
            activity,
            &device.object,
            &surfaces,
            self.session_token,
            &device.handler,
        )
    }

    /// Sends the settings to the session, if there is one.
    pub(super) fn apply(&mut self, env: &mut Env<'_>, trigger_focus: bool) -> JavaResult<()> {
        let info = self.open_info()?;
        let (Some(device), Some(session)) = (&self.device, &self.session) else {
            return Ok(());
        };
        let template = match self.recorder {
            Some(_) => TEMPLATE_RECORD,
            None => TEMPLATE_PREVIEW,
        };
        let targets = self.targets();
        let mut settings = self.settings.request(&info, template);
        let request = camera2::request(env, &device.object, &targets, &settings)?;
        let repeat = jni::jni_str!("setRepeatingRequest");
        camera2::submit(env, session, repeat, &request, &device.handler)?;
        if trigger_focus {
            settings.af_trigger = true;
            let trigger = camera2::request(env, &device.object, &targets, &settings)?;
            let once = jni::jni_str!("capture");
            camera2::submit(env, session, once, &trigger, &device.handler)?;
        }
        Ok(())
    }

    /// The answer to the last `start_session`.
    pub(super) fn session_ready(
        &mut self,
        env: &mut Env<'_>,
        session: &JObject<'_>,
        configured: bool,
    ) {
        let ready = java::in_frame(env, |env| {
            if !configured {
                return Err("the camera refused the capture session".into());
            }
            self.session = Some(env.new_global_ref(session)?);
            // A lens without continuous focus is asked to focus once for the frames.
            let once = self.feed.is_some()
                && self.info.is_some_and(|info| {
                    geometry::focus_mode(info.af_modes, false) == geometry::AF_AUTO
                });
            self.apply(env, self.settings.focus == FocusMode::Locked || once)
        });
        self.failure = ready.clone().err();
        if let Some(error) = &self.failure {
            log::warn!("camera: {error}");
        }
        if let Some(waiter) = self.waiter.take() {
            // No one waits after a timeout.
            let _ = waiter.send(ready);
        }
    }

    /// Gives the camera back. A running recording is kept for `stop_video_recording`.
    pub(super) fn release(&mut self, env: &mut Env<'_>) {
        if let Some(recorder) = self.recorder.take() {
            match recorder.started {
                true => self.finished = Some(recorder.finish(env)),
                false => recorder.discard(env),
            }
        }
        if let Some(session) = self.session.take() {
            let_go(env, &session, jni::jni_str!("close"));
        }
        self.close_feed(env);
        self.session_token = 0;
        self.waiter = None;
        if let Some(device) = self.device.take() {
            device.close(env);
        }
    }
}
