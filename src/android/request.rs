//! What only an Activity gets back: a permission answer and the result of another
//! Activity.
//!
//! `GpuiRequestActivity` (or a Package's own Activity of the same shape) is started
//! with the id of a request; what Android tells it passes through the exports below,
//! on the UI thread, and ends the request once. One request is open at a time.

use super::java::{self, JavaResult};
use super::jni::{self as jni_helpers, JniExt};
use super::picker::Slot;
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use parking_lot::Mutex;
use std::ffi::c_void;

pub(crate) const ACTIVITY: &str = "io.github.c_noblet.gpui_pocket.GpuiRequestActivity";
const REQUEST_EXTRA: &str = "io.github.c_noblet.gpui_pocket.REQUEST";
/// The one request code: the id in the Activity's intent tells requests apart.
pub(crate) const REQUEST_CODE: i32 = 9010;

/// How a request ended.
pub(crate) enum Answer {
    /// `onActivityResult`.
    Result {
        ok: bool,
        data: Option<Global<JObject<'static>>>,
        screen: Screen,
    },
    /// `onRequestPermissionsResult`; not `answered` when Android dropped the dialog.
    #[cfg_attr(
        not(feature = "permission_handler"),
        allow(dead_code, reason = "only permission requests read it")
    )]
    Permissions { answered: bool },
    /// A biometric prompt's answer: its error code, 0 for success.
    #[cfg_attr(
        not(feature = "local_auth"),
        allow(dead_code, reason = "only local_auth reads it")
    )]
    Prompt { error: i32 },
    /// The Activity went away with no result: the request was cancelled.
    Cancelled,
    /// Nothing could be asked.
    Failed(String),
}

/// The Activity that holds a result's temporary URI grants. Dropping it finishes it.
pub(crate) struct Screen(Global<JObject<'static>>);

impl Screen {
    pub(crate) fn activity(&self) -> &JObject<'static> {
        &self.0
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        // `finish` belongs to the UI thread, which this may not be.
        let finished = jni_helpers::with_env(|env| {
            env.call_method(
                &self.0,
                jni::jni_str!("gpuiFinish"),
                jni::jni_sig!("()V"),
                &[],
            )
            .e()
            .map(drop)
        });
        if let Err(error) = finished {
            log::warn!("could not finish a request Activity: {error}");
        }
    }
}

type Launch = Box<dyn FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<()> + Send>;
type Done = Box<dyn FnOnce(&mut Env<'_>, Answer) + Send>;

struct Pending {
    /// Run once, by the Activity this request started.
    launch: Option<Launch>,
    done: Done,
}

static PENDING: Mutex<Slot<Pending>> = Mutex::new(Slot::new());

fn take(id: u64) -> Option<Pending> {
    PENDING.lock().take(id)
}

/// Whether this thread may wait for an answer. The UI thread delivers it, and GPUI's
/// thread answers the pause the request's Activity causes: either would wait forever.
#[allow(dead_code, reason = "only the Packages that wait call it")]
pub(crate) fn refuse_blocking() -> Result<(), String> {
    // SAFETY: both calls only read the ids of this process and thread.
    let on_ui_thread = unsafe { libc::gettid() == libc::getpid() };
    if on_ui_thread || jni_helpers::on_gpui_thread() {
        return Err(
            "this call waits for Android: make it from a background thread, not from GPUI's or the UI thread"
                .into(),
        );
    }
    Ok(())
}

/// Starts `class`, which runs `launch` once it exists. `done` is called once.
pub(crate) fn open(
    class: &str,
    launch: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<()> + Send + 'static,
    done: impl FnOnce(&mut Env<'_>, Answer) + Send + 'static,
) -> Result<(), String> {
    let pending = Pending {
        launch: Some(Box::new(launch)),
        done: Box::new(done),
    };
    let opened = PENDING.lock().open(pending);
    let Ok(id) = opened else {
        return Err("another picker or permission request is already open".into());
    };
    let started = java::call(|env, activity| start(env, activity, class, id));
    if started.is_err() {
        take(id);
    }
    started
}

/// Opens a request and waits on this thread for its answer.
#[allow(dead_code, reason = "only the Packages that wait call it")]
pub(crate) fn wait(
    class: &str,
    launch: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<()> + Send + 'static,
) -> Result<Answer, String> {
    refuse_blocking()?;
    let (sender, receiver) = std::sync::mpsc::channel();
    open(class, launch, move |_, answer| {
        // The receiver only goes with the thread that waits.
        let _ = sender.send(answer);
    })?;
    match receiver.recv().map_err(|error| error.to_string())? {
        Answer::Failed(error) => Err(error),
        answer @ (Answer::Result { .. }
        | Answer::Permissions { .. }
        | Answer::Prompt { .. }
        | Answer::Cancelled) => Ok(answer),
    }
}

#[expect(clippy::cast_possible_wrap, reason = "ids count requests from 1")]
fn start(env: &mut Env<'_>, activity: &JObject<'_>, class: &str, id: u64) -> JavaResult<()> {
    let class = jni_helpers::load_class(env, activity, class)?;
    let intent = env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Landroid/content/Context;Ljava/lang/Class;)V"),
        &[JValue::Object(activity), JValue::Object(&class)],
    )?;
    let key = env.new_string(REQUEST_EXTRA)?;
    env.call_method(
        &intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;J)Landroid/content/Intent;"),
        &[JValue::Object(&key), JValue::Long(id as i64)],
    )?;
    env.call_method(
        activity,
        jni::jni_str!("startActivity"),
        jni::jni_sig!("(Landroid/content/Intent;)V"),
        &[JValue::Object(&intent)],
    )?;
    Ok(())
}

/// The id of the request a request Activity was started for.
#[expect(clippy::cast_sign_loss, reason = "the extra holds an id put by start")]
fn request_id(env: &mut Env<'_>, screen: &JObject<'_>) -> JavaResult<u64> {
    let intent = env
        .call_method(
            screen,
            jni::jni_str!("getIntent"),
            jni::jni_sig!("()Landroid/content/Intent;"),
            &[],
        )?
        .l()?;
    let key = env.new_string(REQUEST_EXTRA)?;
    let id = env
        .call_method(
            &intent,
            jni::jni_str!("getLongExtra"),
            jni::jni_sig!("(Ljava/lang/String;J)J"),
            &[JValue::Object(&key), JValue::Long(0)],
        )?
        .j()?;
    Ok(id as u64)
}

fn finish(env: &mut Env<'_>, screen: &JObject<'_>) -> JavaResult<()> {
    env.call_method(screen, jni::jni_str!("finish"), jni::jni_sig!("()V"), &[])?;
    Ok(())
}

/// Runs a native of a request Activity.
fn native(
    screen: *mut c_void,
    handle: impl FnOnce(&mut Env<'_>, &JObject<'_>, u64) -> JavaResult<()>,
) {
    let handled = jni_helpers::with_env(|env| {
        // SAFETY: JNI hands a live local reference for the length of the native call.
        let screen = unsafe { JObject::from_raw(env, screen.cast()) };
        java::in_frame(env, |env| {
            let id = request_id(env, &screen)?;
            handle(env, &screen, id)
        })
    });
    if let Err(error) = handled {
        log::error!("request: {error}");
    }
}

pub(crate) fn created(screen: *mut c_void, restored: bool) {
    native(screen, |env, screen, id| {
        let launch = PENDING
            .lock()
            .get_mut(id)
            .map(|pending| pending.launch.take());
        // After process death the request that started this Activity is gone.
        let Some(launch) = launch else {
            return finish(env, screen);
        };
        // A recreated Activity still waits for the answer to what it asked.
        let Some(launch) = launch.filter(|_| !restored) else {
            return Ok(());
        };
        if let Err(error) = java::in_frame(env, |env| launch(env, screen)) {
            if let Some(pending) = take(id) {
                (pending.done)(env, Answer::Failed(error));
            }
            finish(env, screen)?;
        }
        Ok(())
    });
}

/// `Activity.RESULT_OK`.
const RESULT_OK: i32 = -1;

pub(crate) fn answered(screen: *mut c_void, result: i32, data: *mut c_void) {
    native(screen, |env, screen, id| {
        let Some(pending) = take(id) else {
            return finish(env, screen);
        };
        // SAFETY: JNI hands a live local reference, or null, for the length of the call.
        let data = unsafe { JObject::from_raw(env, data.cast()) };
        let data = match data.is_null() {
            true => None,
            false => Some(env.new_global_ref(&data)?),
        };
        let answer = Answer::Result {
            ok: result == RESULT_OK,
            data,
            screen: Screen(env.new_global_ref(screen)?),
        };
        (pending.done)(env, answer);
        Ok(())
    });
}

pub(crate) fn permissions_answered(screen: *mut c_void, answered: bool) {
    native(screen, |env, screen, id| {
        if let Some(pending) = take(id) {
            (pending.done)(env, Answer::Permissions { answered });
        }
        finish(env, screen)
    });
}

#[allow(dead_code, reason = "only local_auth calls it")]
pub(crate) fn prompt_answered(screen: *mut c_void, error: i32) {
    native(screen, |env, screen, id| {
        if let Some(pending) = take(id) {
            (pending.done)(env, Answer::Prompt { error });
        }
        finish(env, screen)
    });
}

pub(crate) fn destroyed(screen: *mut c_void) {
    native(screen, |env, _, id| {
        if let Some(pending) = take(id) {
            (pending.done)(env, Answer::Cancelled);
        }
        Ok(())
    });
}

/// `GpuiRequestActivity.onCreate`.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiRequestActivity_nativeCreated(
    _env: *mut c_void,
    screen: *mut c_void,
    restored: bool,
) {
    created(screen, restored);
}

/// `GpuiRequestActivity.onActivityResult`.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity and a result `Intent` or null.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiRequestActivity_nativeResult(
    _env: *mut c_void,
    screen: *mut c_void,
    request: i32,
    result: i32,
    data: *mut c_void,
) {
    if request == REQUEST_CODE {
        answered(screen, result, data);
    }
}

/// `GpuiRequestActivity.onRequestPermissionsResult`.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiRequestActivity_nativePermissions(
    _env: *mut c_void,
    screen: *mut c_void,
    answered: bool,
) {
    permissions_answered(screen, answered);
}

/// `GpuiRequestActivity.onDestroy`, when it is finishing.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiRequestActivity_nativeDestroyed(
    _env: *mut c_void,
    screen: *mut c_void,
) {
    destroyed(screen);
}
