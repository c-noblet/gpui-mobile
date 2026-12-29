// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `android.media.MediaPlayer`, for the audio and video Packages.
//!
//! A registry lock is never held across a Java call: `prepare` can wait on the network,
//! and the UI thread takes the same lock when a video surface comes or goes.

#![allow(
    dead_code,
    reason = "audio and video_player each use a part of the player"
)]

use super::java::{self, JavaResult};
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use jni::strings::JNIStr;
use parking_lot::Mutex;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// `MediaPlayer.SEEK_CLOSEST`.
const SEEK_CLOSEST: i32 = 3;

pub(crate) struct Player {
    object: Global<JObject<'static>>,
    loaded: AtomicBool,
}

pub(crate) struct Players {
    /// The next id and the players by id.
    state: Mutex<(u32, BTreeMap<u32, Arc<Player>>)>,
}

impl Players {
    pub(crate) const fn new() -> Self {
        Self {
            state: Mutex::new((1, BTreeMap::new())),
        }
    }

    pub(crate) fn create(&self) -> Result<u32, String> {
        let object = java::call(|env, _| {
            let player = env.new_object(
                jni::jni_str!("android/media/MediaPlayer"),
                jni::jni_sig!("()V"),
                &[],
            )?;
            Ok(env.new_global_ref(&player)?)
        })?;
        let player = Arc::new(Player {
            object,
            loaded: AtomicBool::new(false),
        });
        let mut state = self.state.lock();
        let id = state.0;
        state.0 = id.wrapping_add(1);
        state.1.insert(id, player);
        Ok(id)
    }

    pub(crate) fn get(&self, id: u32) -> Result<Arc<Player>, String> {
        let player = self.state.lock().1.get(&id).cloned();
        player.ok_or_else(|| "the player is disposed".into())
    }

    /// Releases the player of `id`, if it still exists.
    pub(crate) fn dispose(&self, id: u32) -> Result<(), String> {
        let player = self.state.lock().1.remove(&id);
        match player {
            Some(player) => player.run(jni::jni_str!("release")),
            None => Ok(()),
        }
    }
}

/// An address Android resolves through a `ContentResolver`, as opposed to a path or a
/// network address `MediaPlayer` opens itself.
fn needs_resolver(source: &str) -> bool {
    source.split_once("://").is_some_and(|(scheme, _)| {
        !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https")
    })
}

fn set_source(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    player: &JObject<'_>,
    source: &str,
) -> JavaResult<()> {
    let text = env.new_string(source)?;
    if !needs_resolver(source) {
        env.call_method(
            player,
            jni::jni_str!("setDataSource"),
            jni::jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&text)],
        )?;
        return Ok(());
    }
    let uri = env
        .call_static_method(
            jni::jni_str!("android/net/Uri"),
            jni::jni_str!("parse"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
            &[JValue::Object(&text)],
        )?
        .l()?;
    env.call_method(
        player,
        jni::jni_str!("setDataSource"),
        jni::jni_sig!("(Landroid/content/Context;Landroid/net/Uri;)V"),
        &[JValue::Object(activity), JValue::Object(&uri)],
    )?;
    Ok(())
}

impl Player {
    fn with<T>(
        &self,
        f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<T>,
    ) -> Result<T, String> {
        java::call(|env, _| f(env, &self.object))
    }

    /// Calls a method that takes and returns nothing.
    fn run(&self, method: &JNIStr) -> Result<(), String> {
        self.with(|env, player| {
            env.call_method(player, method, jni::jni_sig!("()V"), &[])?;
            Ok(())
        })
    }

    fn int(&self, method: &JNIStr) -> Result<i32, String> {
        self.with(|env, player| {
            Ok(env
                .call_method(player, method, jni::jni_sig!("()I"), &[])?
                .i()?)
        })
    }

    /// `Err` before a source has loaded: `MediaPlayer` would only log a call then.
    fn loaded(&self) -> Result<(), String> {
        match self.loaded.load(Ordering::Acquire) {
            true => Ok(()),
            false => Err("load a source first".into()),
        }
    }

    /// Opens a path or an address and waits until it can play.
    pub(crate) fn load(&self, source: &str) -> Result<(), String> {
        self.loaded.store(false, Ordering::Release);
        self.run(jni::jni_str!("reset"))?;
        java::call(|env, activity| set_source(env, activity, &self.object, source))?;
        self.run(jni::jni_str!("prepare"))?;
        self.loaded.store(true, Ordering::Release);
        Ok(())
    }

    pub(crate) fn play(&self) -> Result<(), String> {
        self.loaded()?;
        self.run(jni::jni_str!("start"))
    }

    pub(crate) fn pause(&self) -> Result<(), String> {
        self.loaded()?;
        // A player that is not playing is already paused; `pause` would be an error.
        match self.is_playing()? {
            true => self.run(jni::jni_str!("pause")),
            false => Ok(()),
        }
    }

    /// Stops and goes back to the start, ready to play again.
    pub(crate) fn stop(&self) -> Result<(), String> {
        self.loaded()?;
        self.run(jni::jni_str!("stop"))?;
        self.run(jni::jni_str!("prepare"))?;
        self.seek(0)
    }

    /// Seeks to the closest frame, not the closest key frame.
    #[expect(clippy::cast_possible_wrap, reason = "no medium is 2^63 ms long")]
    pub(crate) fn seek(&self, position_ms: u64) -> Result<(), String> {
        self.loaded()?;
        self.with(|env, player| {
            env.call_method(
                player,
                jni::jni_str!("seekTo"),
                jni::jni_sig!("(JI)V"),
                &[JValue::Long(position_ms as i64), JValue::Int(SEEK_CLOSEST)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn set_volume(&self, volume: f32) -> Result<(), String> {
        let volume = volume.clamp(0.0, 1.0);
        self.with(|env, player| {
            env.call_method(
                player,
                jni::jni_str!("setVolume"),
                jni::jni_sig!("(FF)V"),
                &[JValue::Float(volume), JValue::Float(volume)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn set_speed(&self, speed: f32) -> Result<(), String> {
        self.loaded()?;
        self.with(|env, player| {
            let params = env
                .call_method(
                    player,
                    jni::jni_str!("getPlaybackParams"),
                    jni::jni_sig!("()Landroid/media/PlaybackParams;"),
                    &[],
                )?
                .l()?;
            env.call_method(
                &params,
                jni::jni_str!("setSpeed"),
                jni::jni_sig!("(F)Landroid/media/PlaybackParams;"),
                &[JValue::Float(speed)],
            )?;
            env.call_method(
                player,
                jni::jni_str!("setPlaybackParams"),
                jni::jni_sig!("(Landroid/media/PlaybackParams;)V"),
                &[JValue::Object(&params)],
            )?;
            Ok(())
        })
    }

    pub(crate) fn set_looping(&self, looping: bool) -> Result<(), String> {
        self.with(|env, player| {
            env.call_method(
                player,
                jni::jni_str!("setLooping"),
                jni::jni_sig!("(Z)V"),
                &[JValue::Bool(looping)],
            )?;
            Ok(())
        })
    }

    /// Where playback is, 0 before a source has loaded.
    pub(crate) fn position(&self) -> Result<u64, String> {
        match self.loaded() {
            Ok(()) => {
                Ok(u64::try_from(self.int(jni::jni_str!("getCurrentPosition"))?).unwrap_or(0))
            }
            Err(_) => Ok(0),
        }
    }

    /// The length, 0 before a source has loaded and for a stream that has none.
    pub(crate) fn duration(&self) -> Result<u64, String> {
        match self.loaded() {
            Ok(()) => Ok(u64::try_from(self.int(jni::jni_str!("getDuration"))?).unwrap_or(0)),
            Err(_) => Ok(0),
        }
    }

    pub(crate) fn video_size(&self) -> Result<(u32, u32), String> {
        let width = self.int(jni::jni_str!("getVideoWidth"))?;
        let height = self.int(jni::jni_str!("getVideoHeight"))?;
        Ok((
            u32::try_from(width).unwrap_or(0),
            u32::try_from(height).unwrap_or(0),
        ))
    }

    pub(crate) fn is_playing(&self) -> Result<bool, String> {
        self.with(|env, player| {
            Ok(env
                .call_method(
                    player,
                    jni::jni_str!("isPlaying"),
                    jni::jni_sig!("()Z"),
                    &[],
                )?
                .z()?)
        })
    }

    /// Where the video is drawn; `None` when the surface goes.
    pub(crate) fn set_surface(&self, surface: Option<&JObject<'_>>) -> Result<(), String> {
        let none = JObject::null();
        self.with(|env, player| {
            env.call_method(
                player,
                jni::jni_str!("setSurface"),
                jni::jni_sig!("(Landroid/view/Surface;)V"),
                &[JValue::Object(surface.unwrap_or(&none))],
            )?;
            Ok(())
        })
    }
}
