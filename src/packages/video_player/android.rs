// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `MediaPlayer`, drawn into a `SurfaceView` among the native views.
//!
//! The views belong to `android::views` and the UI thread: disposing a player touches none.

use super::VideoInfo;
use crate::android::java::{self, JavaResult};
use crate::android::jni as jni_helpers;
use crate::android::media_player::{Player, Players};
use jni::Env;
use jni::objects::{JObject, JValue};
use std::ffi::c_void;

const SURFACE_CALLBACK: &str = "io.github.c_noblet.gpui_pocket.GpuiVideoSurface";

static PLAYERS: Players = Players::new();

pub(super) fn create_player() -> Result<u32, String> {
    PLAYERS.create()
}

/// Opens a path or an address: `MediaPlayer` tells them apart.
pub(super) fn load(id: u32, source: &str) -> Result<VideoInfo, String> {
    let player = PLAYERS.get(id)?;
    player.load(source)?;
    let (width, height) = player.video_size()?;
    Ok(VideoInfo {
        duration_ms: player.duration()?,
        width,
        height,
    })
}

pub(super) fn play(id: u32) -> Result<(), String> {
    PLAYERS.get(id)?.play()
}

pub(super) fn pause(id: u32) -> Result<(), String> {
    PLAYERS.get(id)?.pause()
}

pub(super) fn seek(id: u32, position_ms: u64) -> Result<(), String> {
    PLAYERS.get(id)?.seek(position_ms)
}

pub(super) fn set_volume(id: u32, volume: f32) -> Result<(), String> {
    PLAYERS.get(id)?.set_volume(volume)
}

pub(super) fn set_speed(id: u32, speed: f32) -> Result<(), String> {
    PLAYERS.get(id)?.set_speed(speed)
}

pub(super) fn set_looping(id: u32, looping: bool) -> Result<(), String> {
    PLAYERS.get(id)?.set_looping(looping)
}

pub(super) fn position(id: u32) -> Result<u64, String> {
    PLAYERS.get(id)?.position()
}

pub(super) fn duration(id: u32) -> Result<u64, String> {
    PLAYERS.get(id)?.duration()
}

pub(super) fn video_size(id: u32) -> Result<(u32, u32), String> {
    PLAYERS.get(id)?.video_size()
}

pub(super) fn is_playing(id: u32) -> Result<bool, String> {
    PLAYERS.get(id)?.is_playing()
}

pub(super) fn dispose(id: u32) -> Result<(), String> {
    PLAYERS.dispose(id)
}

/// The view a player draws into. UI thread only.
pub(super) fn surface_view<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
    id: u32,
) -> JavaResult<JObject<'local>> {
    PLAYERS.get(id)?;
    let view = env.new_object(
        jni::jni_str!("android/view/SurfaceView"),
        jni::jni_sig!("(Landroid/content/Context;)V"),
        &[JValue::Object(activity)],
    )?;
    // Above GPUI's own surface.
    env.call_method(
        &view,
        jni::jni_str!("setZOrderOnTop"),
        jni::jni_sig!("(Z)V"),
        &[JValue::Bool(true)],
    )?;
    let holder = env
        .call_method(
            &view,
            jni::jni_str!("getHolder"),
            jni::jni_sig!("()Landroid/view/SurfaceHolder;"),
            &[],
        )?
        .l()?;
    let class = jni_helpers::load_class(env, activity, SURFACE_CALLBACK)?;
    let player = i32::try_from(id).map_err(|_| "no such player")?;
    let callback = env.new_object(&class, jni::jni_sig!("(I)V"), &[JValue::Int(player)])?;
    env.call_method(
        &holder,
        jni::jni_str!("addCallback"),
        jni::jni_sig!("(Landroid/view/SurfaceHolder$Callback;)V"),
        &[JValue::Object(&callback)],
    )?;
    Ok(view)
}

fn attach(player: &Player, surface: Option<&JObject<'_>>) -> Result<(), String> {
    player.set_surface(surface)?;
    // Seeking to where it is makes the decoder draw a frame into the new surface.
    match surface.is_some() && player.position()? > 0 {
        true => player.seek(player.position()?),
        false => Ok(()),
    }
}

/// `GpuiVideoSurface`: a surface came, or went when it is null.
///
/// # Safety
/// Called by JNI on the UI thread with a live `Surface` or null.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiVideoSurface_nativeSurface(
    _env: *mut c_void,
    _callback: *mut c_void,
    id: i32,
    surface: *mut c_void,
) {
    // A disposed player has nothing left to draw.
    let Ok(player) = u32::try_from(id)
        .map_err(|_| String::new())
        .and_then(|id| PLAYERS.get(id))
    else {
        return;
    };
    let attached = jni_helpers::with_env(|env| {
        // SAFETY: JNI hands a live local reference, or null, for the length of the call.
        let surface = unsafe { JObject::from_raw(env, surface.cast()) };
        java::in_frame(env, |_| {
            Ok(attach(&player, Some(&surface).filter(|s| !s.is_null()))?)
        })
    });
    if let Err(error) = attached {
        log::warn!("video_player: {error}");
    }
}
