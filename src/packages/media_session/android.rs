// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `android.media.session.MediaSession` and its notification.
//!
//! The session's callback runs on the UI thread and only reads [`ACTIVE`], so it never
//! waits for a thread that holds [`SESSION`].

use super::MediaAction;
use crate::android::java::{self, JavaResult, system_service};
use crate::android::jni as jni_helpers;
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use jni::strings::JNIStr;
use parking_lot::Mutex;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};

const CALLBACK: &str = "io.github.c_noblet.gpui_pocket.GpuiMediaCallback";
const RECEIVER: &str = "io.github.c_noblet.gpui_pocket.GpuiMediaReceiver";
const ACTION_EXTRA: &str = "io.github.c_noblet.gpui_pocket.MEDIA_ACTION";
const CHANNEL: &str = "gpui_media_playback";
const NOTIFICATION: i32 = 1001;
/// `NotificationManager.IMPORTANCE_LOW`.
const IMPORTANCE_LOW: i32 = 2;
/// `Notification.VISIBILITY_PUBLIC`.
const PUBLIC: i32 = 1;
/// `PendingIntent.FLAG_UPDATE_CURRENT | PendingIntent.FLAG_IMMUTABLE`.
const PENDING_FLAGS: i32 = 0x0800_0000 | 0x0400_0000;
/// `PlaybackState.STATE_PAUSED` and `STATE_PLAYING`.
const STATE_PAUSED: i32 = 2;
const STATE_PLAYING: i32 = 3;
/// `PlaybackState.ACTION_STOP`, `PAUSE`, `PLAY`, `SKIP_TO_PREVIOUS`, `SKIP_TO_NEXT`,
/// `SEEK_TO` and `PLAY_PAUSE`: without them Android drops the media keys.
const ACTIONS: i64 = 1 | 2 | 4 | 16 | 32 | 256 | 512;

struct Session {
    session: Global<JObject<'static>>,
    title: String,
    artist: String,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);
/// Whether there is a session: what arrives without one is dropped.
static ACTIVE: AtomicBool = AtomicBool::new(false);

/// The codes `GpuiMediaCallback` and `GpuiMediaReceiver` send.
fn action(code: i32) -> Option<MediaAction> {
    match code {
        0 => Some(MediaAction::Play),
        1 => Some(MediaAction::Pause),
        2 => Some(MediaAction::Stop),
        3 => Some(MediaAction::Next),
        4 => Some(MediaAction::Previous),
        _ => None,
    }
}

fn set_state(
    env: &mut Env<'_>,
    session: &JObject<'_>,
    state: i32,
    position_ms: i64,
    speed: f32,
) -> JavaResult<()> {
    let builder = env.new_object(
        jni::jni_str!("android/media/session/PlaybackState$Builder"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    env.call_method(
        &builder,
        jni::jni_str!("setActions"),
        jni::jni_sig!("(J)Landroid/media/session/PlaybackState$Builder;"),
        &[JValue::Long(ACTIONS)],
    )?;
    env.call_method(
        &builder,
        jni::jni_str!("setState"),
        jni::jni_sig!("(IJF)Landroid/media/session/PlaybackState$Builder;"),
        &[
            JValue::Int(state),
            JValue::Long(position_ms),
            JValue::Float(speed),
        ],
    )?;
    let built = env
        .call_method(
            &builder,
            jni::jni_str!("build"),
            jni::jni_sig!("()Landroid/media/session/PlaybackState;"),
            &[],
        )?
        .l()?;
    env.call_method(
        session,
        jni::jni_str!("setPlaybackState"),
        jni::jni_sig!("(Landroid/media/session/PlaybackState;)V"),
        &[JValue::Object(&built)],
    )?;
    Ok(())
}

fn set_active(env: &mut Env<'_>, session: &JObject<'_>) -> JavaResult<()> {
    env.call_method(
        session,
        jni::jni_str!("setActive"),
        jni::jni_sig!("(Z)V"),
        &[JValue::Bool(true)],
    )?;
    Ok(())
}

/// The callback is given the main looper: this thread may have none.
fn set_callback(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    session: &JObject<'_>,
) -> JavaResult<()> {
    let class = jni_helpers::load_class(env, activity, CALLBACK)?;
    let callback = env.new_object(&class, jni::jni_sig!("()V"), &[])?;
    let looper = env
        .call_static_method(
            jni::jni_str!("android/os/Looper"),
            jni::jni_str!("getMainLooper"),
            jni::jni_sig!("()Landroid/os/Looper;"),
            &[],
        )?
        .l()?;
    let handler = env.new_object(
        jni::jni_str!("android/os/Handler"),
        jni::jni_sig!("(Landroid/os/Looper;)V"),
        &[JValue::Object(&looper)],
    )?;
    env.call_method(
        session,
        jni::jni_str!("setCallback"),
        jni::jni_sig!("(Landroid/media/session/MediaSession$Callback;Landroid/os/Handler;)V"),
        &[JValue::Object(&callback), JValue::Object(&handler)],
    )?;
    Ok(())
}

fn create_channel(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<()> {
    let id = env.new_string(CHANNEL)?;
    let name = env.new_string("Media Playback")?;
    let channel = env.new_object(
        jni::jni_str!("android/app/NotificationChannel"),
        jni::jni_sig!("(Ljava/lang/String;Ljava/lang/CharSequence;I)V"),
        &[
            JValue::Object(&id),
            JValue::Object(&name),
            JValue::Int(IMPORTANCE_LOW),
        ],
    )?;
    let description = env.new_string("Controls for audio and video playback")?;
    env.call_method(
        &channel,
        jni::jni_str!("setDescription"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&description)],
    )?;
    env.call_method(
        &channel,
        jni::jni_str!("setShowBadge"),
        jni::jni_sig!("(Z)V"),
        &[JValue::Bool(false)],
    )?;
    let manager = system_service(env, activity, "notification")?;
    env.call_method(
        &manager,
        jni::jni_str!("createNotificationChannel"),
        jni::jni_sig!("(Landroid/app/NotificationChannel;)V"),
        &[JValue::Object(&channel)],
    )?;
    Ok(())
}

pub(super) fn init() -> Result<(), String> {
    let mut slot = SESSION.lock();
    if slot.is_some() {
        return Ok(());
    }
    let session = java::call(|env, activity| {
        create_channel(env, activity)?;
        let tag = env.new_string("GpuiMediaSession")?;
        let session = env.new_object(
            jni::jni_str!("android/media/session/MediaSession"),
            jni::jni_sig!("(Landroid/content/Context;Ljava/lang/String;)V"),
            &[JValue::Object(activity), JValue::Object(&tag)],
        )?;
        let global = env.new_global_ref(&session)?;
        let prepared = java::in_frame(env, |env| {
            set_callback(env, activity, &session)?;
            set_state(env, &session, STATE_PAUSED, 0, 1.0)?;
            set_active(env, &session)
        });
        if let Err(error) = prepared {
            release_session(env, &session)?;
            return Err(error.into());
        }
        Ok(global)
    })?;
    *slot = Some(Session {
        session,
        title: String::new(),
        artist: String::new(),
    });
    ACTIVE.store(true, Ordering::Release);
    Ok(())
}

fn put_string(env: &mut Env<'_>, builder: &JObject<'_>, key: &str, value: &str) -> JavaResult<()> {
    let key = env.new_string(key)?;
    let value = env.new_string(value)?;
    env.call_method(
        builder,
        jni::jni_str!("putString"),
        jni::jni_sig!(
            "(Ljava/lang/String;Ljava/lang/String;)Landroid/media/MediaMetadata$Builder;"
        ),
        &[JValue::Object(&key), JValue::Object(&value)],
    )?;
    Ok(())
}

const NOT_STARTED: &str = "there is no media session: call init first";

#[expect(clippy::cast_possible_wrap, reason = "no medium is 2^63 ms long")]
pub(super) fn set_metadata(title: &str, artist: &str, duration_ms: u64) -> Result<(), String> {
    let mut slot = SESSION.lock();
    let session = slot.as_mut().ok_or(NOT_STARTED)?;
    java::call(|env, _| {
        let builder = env.new_object(
            jni::jni_str!("android/media/MediaMetadata$Builder"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        put_string(env, &builder, "android.media.metadata.TITLE", title)?;
        put_string(env, &builder, "android.media.metadata.ARTIST", artist)?;
        let key = env.new_string("android.media.metadata.DURATION")?;
        env.call_method(
            &builder,
            jni::jni_str!("putLong"),
            jni::jni_sig!("(Ljava/lang/String;J)Landroid/media/MediaMetadata$Builder;"),
            &[JValue::Object(&key), JValue::Long(duration_ms as i64)],
        )?;
        let metadata = env
            .call_method(
                &builder,
                jni::jni_str!("build"),
                jni::jni_sig!("()Landroid/media/MediaMetadata;"),
                &[],
            )?
            .l()?;
        env.call_method(
            &session.session,
            jni::jni_str!("setMetadata"),
            jni::jni_sig!("(Landroid/media/MediaMetadata;)V"),
            &[JValue::Object(&metadata)],
        )?;
        Ok(())
    })?;
    session.title = title.into();
    session.artist = artist.into();
    Ok(())
}

#[expect(clippy::cast_possible_wrap, reason = "no medium is 2^63 ms long")]
pub(super) fn set_playback_state(
    is_playing: bool,
    position_ms: u64,
    speed: f32,
) -> Result<(), String> {
    let slot = SESSION.lock();
    let session = slot.as_ref().ok_or(NOT_STARTED)?;
    java::call(|env, activity| {
        let state = match is_playing {
            true => STATE_PLAYING,
            false => STATE_PAUSED,
        };
        set_state(env, &session.session, state, position_ms as i64, speed)?;
        notify(env, activity, session, is_playing)
    })
}

fn drawable(env: &mut Env<'_>, name: &JNIStr) -> JavaResult<i32> {
    Ok(env
        .get_static_field(
            jni::jni_str!("android/R$drawable"),
            name,
            jni::jni_sig!("I"),
        )?
        .i()?)
}

/// A button that reaches `GpuiMediaReceiver` with `code`.
fn add_button(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    builder: &JObject<'_>,
    icon: &JNIStr,
    title: &str,
    code: i32,
) -> JavaResult<()> {
    let class = jni_helpers::load_class(env, activity, RECEIVER)?;
    let intent = env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Landroid/content/Context;Ljava/lang/Class;)V"),
        &[JValue::Object(activity), JValue::Object(&class)],
    )?;
    java::put_int(env, &intent, ACTION_EXTRA, code)?;
    // The request code keeps the buttons' intents apart.
    let pending = env
        .call_static_method(
            jni::jni_str!("android/app/PendingIntent"),
            jni::jni_str!("getBroadcast"),
            jni::jni_sig!(
                "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;"
            ),
            &[
                JValue::Object(activity),
                JValue::Int(code),
                JValue::Object(&intent),
                JValue::Int(PENDING_FLAGS),
            ],
        )?
        .l()?;
    let icon = drawable(env, icon)?;
    let title = env.new_string(title)?;
    let button = env.new_object(
        jni::jni_str!("android/app/Notification$Action$Builder"),
        jni::jni_sig!("(ILjava/lang/CharSequence;Landroid/app/PendingIntent;)V"),
        &[
            JValue::Int(icon),
            JValue::Object(&title),
            JValue::Object(&pending),
        ],
    )?;
    let button = env
        .call_method(
            &button,
            jni::jni_str!("build"),
            jni::jni_sig!("()Landroid/app/Notification$Action;"),
            &[],
        )?
        .l()?;
    env.call_method(
        builder,
        jni::jni_str!("addAction"),
        jni::jni_sig!("(Landroid/app/Notification$Action;)Landroid/app/Notification$Builder;"),
        &[JValue::Object(&button)],
    )?;
    Ok(())
}

/// Tapping the notification reopens the app.
fn set_content_intent(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    builder: &JObject<'_>,
) -> JavaResult<()> {
    let packages = java::package_manager(env, activity)?;
    let name = java::package_name(env, activity)?;
    let name = env.new_string(name)?;
    let open = env
        .call_method(
            &packages,
            jni::jni_str!("getLaunchIntentForPackage"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
            &[JValue::Object(&name)],
        )?
        .l()?;
    if open.is_null() {
        return Ok(());
    }
    let pending = env
        .call_static_method(
            jni::jni_str!("android/app/PendingIntent"),
            jni::jni_str!("getActivity"),
            jni::jni_sig!(
                "(Landroid/content/Context;ILandroid/content/Intent;I)Landroid/app/PendingIntent;"
            ),
            &[
                JValue::Object(activity),
                JValue::Int(0),
                JValue::Object(&open),
                JValue::Int(PENDING_FLAGS),
            ],
        )?
        .l()?;
    env.call_method(
        builder,
        jni::jni_str!("setContentIntent"),
        jni::jni_sig!("(Landroid/app/PendingIntent;)Landroid/app/Notification$Builder;"),
        &[JValue::Object(&pending)],
    )?;
    Ok(())
}

fn set_style(env: &mut Env<'_>, builder: &JObject<'_>, session: &JObject<'_>) -> JavaResult<()> {
    let style = env.new_object(
        jni::jni_str!("android/app/Notification$MediaStyle"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    let token = env
        .call_method(
            session,
            jni::jni_str!("getSessionToken"),
            jni::jni_sig!("()Landroid/media/session/MediaSession$Token;"),
            &[],
        )?
        .l()?;
    env.call_method(
        &style,
        jni::jni_str!("setMediaSession"),
        jni::jni_sig!(
            "(Landroid/media/session/MediaSession$Token;)Landroid/app/Notification$MediaStyle;"
        ),
        &[JValue::Object(&token)],
    )?;
    let compact = env.new_int_array(3)?;
    compact.set_region(env, 0, &[0, 1, 2])?;
    env.call_method(
        &style,
        jni::jni_str!("setShowActionsInCompactView"),
        jni::jni_sig!("([I)Landroid/app/Notification$MediaStyle;"),
        &[JValue::Object(&compact)],
    )?;
    env.call_method(
        builder,
        jni::jni_str!("setStyle"),
        jni::jni_sig!("(Landroid/app/Notification$Style;)Landroid/app/Notification$Builder;"),
        &[JValue::Object(&style)],
    )?;
    Ok(())
}

fn set_texts(env: &mut Env<'_>, builder: &JObject<'_>, session: &Session) -> JavaResult<()> {
    for (method, text) in [
        (jni::jni_str!("setContentTitle"), &session.title),
        (jni::jni_str!("setContentText"), &session.artist),
    ] {
        let text = env.new_string(text)?;
        env.call_method(
            builder,
            method,
            jni::jni_sig!("(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;"),
            &[JValue::Object(&text)],
        )?;
    }
    Ok(())
}

fn notify(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    session: &Session,
    is_playing: bool,
) -> JavaResult<()> {
    let channel = env.new_string(CHANNEL)?;
    let builder = env.new_object(
        jni::jni_str!("android/app/Notification$Builder"),
        jni::jni_sig!("(Landroid/content/Context;Ljava/lang/String;)V"),
        &[JValue::Object(activity), JValue::Object(&channel)],
    )?;
    set_texts(env, &builder, session)?;
    let small = drawable(env, jni::jni_str!("ic_media_play"))?;
    for (method, value) in [
        (jni::jni_str!("setSmallIcon"), small),
        (jni::jni_str!("setVisibility"), PUBLIC),
    ] {
        env.call_method(
            &builder,
            method,
            jni::jni_sig!("(I)Landroid/app/Notification$Builder;"),
            &[JValue::Int(value)],
        )?;
    }
    env.call_method(
        &builder,
        jni::jni_str!("setOngoing"),
        jni::jni_sig!("(Z)Landroid/app/Notification$Builder;"),
        &[JValue::Bool(is_playing)],
    )?;
    set_content_intent(env, activity, &builder)?;
    let toggle = match is_playing {
        true => (jni::jni_str!("ic_media_pause"), "Pause", 1),
        false => (jni::jni_str!("ic_media_play"), "Play", 0),
    };
    for (icon, title, code) in [
        (jni::jni_str!("ic_media_previous"), "Previous", 4),
        toggle,
        (jni::jni_str!("ic_media_next"), "Next", 3),
    ] {
        add_button(env, activity, &builder, icon, title, code)?;
    }
    set_style(env, &builder, &session.session)?;
    let notification = env
        .call_method(
            &builder,
            jni::jni_str!("build"),
            jni::jni_sig!("()Landroid/app/Notification;"),
            &[],
        )?
        .l()?;
    let manager = system_service(env, activity, "notification")?;
    env.call_method(
        &manager,
        jni::jni_str!("notify"),
        jni::jni_sig!("(ILandroid/app/Notification;)V"),
        &[JValue::Int(NOTIFICATION), JValue::Object(&notification)],
    )?;
    Ok(())
}

fn release_session(env: &mut Env<'_>, session: &JObject<'_>) -> JavaResult<()> {
    env.call_method(session, jni::jni_str!("release"), jni::jni_sig!("()V"), &[])?;
    Ok(())
}

/// Releases the session and removes its notification, with `context`.
fn release_with(env: &mut Env<'_>, context: &JObject<'_>) -> JavaResult<()> {
    let Some(session) = SESSION.lock().take() else {
        return Ok(());
    };
    ACTIVE.store(false, Ordering::Release);
    release_session(env, &session.session)?;
    let manager = system_service(env, context, "notification")?;
    env.call_method(
        &manager,
        jni::jni_str!("cancel"),
        jni::jni_sig!("(I)V"),
        &[JValue::Int(NOTIFICATION)],
    )?;
    Ok(())
}

pub(super) fn release() -> Result<(), String> {
    java::call(release_with)
}

/// [`release`] for `GpuiActivity.onDestroy`, with the Activity being destroyed.
pub(crate) fn release_on_destroy(env: &mut Env<'_>, activity: &JObject<'_>) -> Result<(), String> {
    java::in_frame(env, |env| release_with(env, activity))
}

/// `GpuiMediaCallback`'s actions.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiMediaCallback_nativeAction(
    _env: *mut c_void,
    _callback: *mut c_void,
    code: i32,
) {
    if !ACTIVE.load(Ordering::Acquire) {
        return;
    }
    if let Some(action) = action(code) {
        super::notify_action(action);
    }
}

/// `GpuiMediaCallback.onSeekTo`.
///
/// # Safety
/// Called by JNI on the UI thread.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiMediaCallback_nativeSeek(
    _env: *mut c_void,
    _callback: *mut c_void,
    position_ms: i64,
) {
    if ACTIVE.load(Ordering::Acquire) {
        super::notify_seek(u64::try_from(position_ms).unwrap_or(0));
    }
}
