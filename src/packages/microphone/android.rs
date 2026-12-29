// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `MediaRecorder`. Its calls do not wait for the UI thread, so the lock is held across them.

use super::{AudioFormat, Recording, RecordingConfig};
use crate::android::java::{self, JavaResult};
use crate::android::jni as jni_helpers;
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use jni::strings::JNIStr;
use parking_lot::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

/// `MediaRecorder.AudioSource.MIC`.
const SOURCE_MIC: i32 = 1;
/// The largest value `getMaxAmplitude` returns.
const MAX_AMPLITUDE: f64 = 32767.0;

struct Session {
    recorder: Global<JObject<'static>>,
    path: String,
    started: Instant,
    paused: bool,
}

enum State {
    Idle,
    Recording(Session),
    /// The app was paused: what the recording gave, until it is asked for.
    Interrupted(Result<Recording, String>),
}

static STATE: Mutex<State> = Mutex::new(State::Idle);
static IN_BACKGROUND: AtomicBool = AtomicBool::new(false);

/// The file extension, `MediaRecorder.OutputFormat` and `MediaRecorder.AudioEncoder`.
/// Android has no WAV output: it picks its default under that name.
fn encoding(format: AudioFormat) -> (&'static str, i32, i32) {
    match format {
        AudioFormat::Aac => ("m4a", 2, 3),
        AudioFormat::Wav => ("wav", 0, 0),
        AudioFormat::Amr => ("amr", 3, 1),
    }
}

pub(super) fn is_available() -> bool {
    java::call(|_, _| Ok(())).is_ok()
}

pub(super) fn set_background_recording(keep: bool) {
    IN_BACKGROUND.store(keep, Ordering::Release);
}

fn new_path(env: &mut Env<'_>, activity: &JObject<'_>, extension: &str) -> JavaResult<String> {
    let directory = env
        .call_method(
            activity,
            jni::jni_str!("getCacheDir"),
            jni::jni_sig!("()Ljava/io/File;"),
            &[],
        )?
        .l()?;
    let directory = env
        .call_method(
            &directory,
            jni::jni_str!("getAbsolutePath"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let uuid = env
        .call_static_method(
            jni::jni_str!("java/util/UUID"),
            jni::jni_str!("randomUUID"),
            jni::jni_sig!("()Ljava/util/UUID;"),
            &[],
        )?
        .l()?;
    let uuid = env
        .call_method(
            &uuid,
            jni::jni_str!("toString"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    Ok(format!(
        "{}/recording_{}.{extension}",
        jni_helpers::get_string(env, &directory),
        jni_helpers::get_string(env, &uuid)
    ))
}

fn set_int(env: &mut Env<'_>, target: &JObject<'_>, method: &JNIStr, value: i32) -> JavaResult<()> {
    env.call_method(target, method, jni::jni_sig!("(I)V"), &[JValue::Int(value)])?;
    Ok(())
}

fn run(env: &mut Env<'_>, target: &JObject<'_>, method: &JNIStr) -> JavaResult<()> {
    env.call_method(target, method, jni::jni_sig!("()V"), &[])?;
    Ok(())
}

fn new_recorder<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    let class = jni::jni_str!("android/media/MediaRecorder");
    // The constructor without a Context is deprecated from Android 12.
    Ok(if java::sdk_int(env)? >= 31 {
        env.new_object(
            class,
            jni::jni_sig!("(Landroid/content/Context;)V"),
            &[JValue::Object(activity)],
        )?
    } else {
        env.new_object(class, jni::jni_sig!("()V"), &[])?
    })
}

fn configure(
    env: &mut Env<'_>,
    recorder: &JObject<'_>,
    config: &RecordingConfig,
    path: &str,
) -> JavaResult<()> {
    let (_, output, encoder) = encoding(config.format);
    for (method, value) in [
        (jni::jni_str!("setAudioSource"), SOURCE_MIC),
        (jni::jni_str!("setOutputFormat"), output),
        (jni::jni_str!("setAudioEncoder"), encoder),
        (
            jni::jni_str!("setAudioSamplingRate"),
            i32::try_from(config.sample_rate).map_err(|_| "the sample rate is too high")?,
        ),
        (
            jni::jni_str!("setAudioChannels"),
            i32::from(config.channels),
        ),
        (
            jni::jni_str!("setAudioEncodingBitRate"),
            i32::try_from(config.bit_rate).map_err(|_| "the bit rate is too high")?,
        ),
    ] {
        set_int(env, recorder, method, value)?;
    }
    let path = env.new_string(path)?;
    env.call_method(
        recorder,
        jni::jni_str!("setOutputFile"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&path)],
    )?;
    run(env, recorder, jni::jni_str!("prepare"))?;
    run(env, recorder, jni::jni_str!("start"))
}

fn release(recorder: &Global<JObject<'static>>) {
    let released = java::call(|env, _| run(env, recorder, jni::jni_str!("release")));
    if let Err(error) = released {
        log::warn!("microphone: could not release the recorder: {error}");
    }
}

pub(super) fn start_recording(config: &RecordingConfig) -> Result<String, String> {
    let mut state = STATE.lock();
    if matches!(*state, State::Recording(_)) {
        return Err("already recording".into());
    }
    let (recorder, path) = java::call(|env, activity| {
        let path = new_path(env, activity, encoding(config.format).0)?;
        let recorder = new_recorder(env, activity)?;
        let global = env.new_global_ref(&recorder)?;
        if let Err(error) = java::in_frame(env, |env| configure(env, &recorder, config, &path)) {
            run(env, &recorder, jni::jni_str!("release"))?;
            return Err(error.into());
        }
        Ok((global, path))
    })?;
    *state = State::Recording(Session {
        recorder,
        path: path.clone(),
        started: Instant::now(),
        paused: false,
    });
    Ok(path)
}

fn finish(session: Session) -> Result<Recording, String> {
    let stopped = java::call(|env, _| run(env, &session.recorder, jni::jni_str!("stop")));
    let duration_ms = u64::try_from(session.started.elapsed().as_millis()).unwrap_or(u64::MAX);
    release(&session.recorder);
    stopped.map(|()| Recording {
        path: session.path,
        duration_ms,
    })
}

pub(super) fn stop_recording() -> Result<Recording, String> {
    match std::mem::replace(&mut *STATE.lock(), State::Idle) {
        State::Recording(session) => finish(session),
        State::Interrupted(recording) => recording,
        State::Idle => Err("not recording".into()),
    }
}

/// Gives the microphone back, unless the app asked to record in the background.
pub(super) fn app_paused() {
    if IN_BACKGROUND.load(Ordering::Acquire) {
        return;
    }
    let mut state = STATE.lock();
    *state = match std::mem::replace(&mut *state, State::Idle) {
        State::Recording(session) => State::Interrupted(finish(session)),
        other @ (State::Idle | State::Interrupted(_)) => other,
    };
}

pub(super) fn is_recording() -> bool {
    matches!(*STATE.lock(), State::Recording(_))
}

/// Pauses or resumes the recording.
fn set_paused(paused: bool) -> Result<(), String> {
    let (method, error) = match paused {
        true => (jni::jni_str!("pause"), "no recording to pause"),
        false => (jni::jni_str!("resume"), "no paused recording to resume"),
    };
    let mut state = STATE.lock();
    let State::Recording(session) = &mut *state else {
        return Err(error.into());
    };
    if session.paused == paused {
        return Err(error.into());
    }
    java::call(|env, _| run(env, &session.recorder, method))?;
    session.paused = paused;
    Ok(())
}

pub(super) fn pause_recording() -> Result<(), String> {
    set_paused(true)
}

pub(super) fn resume_recording() -> Result<(), String> {
    set_paused(false)
}

/// From 0 to 1; 0 while nothing is being recorded.
pub(super) fn get_amplitude() -> Result<f64, String> {
    let state = STATE.lock();
    let State::Recording(session) = &*state else {
        return Ok(0.0);
    };
    if session.paused {
        return Ok(0.0);
    }
    let amplitude = java::call(|env, _| {
        Ok(env
            .call_method(
                &session.recorder,
                jni::jni_str!("getMaxAmplitude"),
                jni::jni_sig!("()I"),
                &[],
            )?
            .i()?)
    })?;
    Ok((f64::from(amplitude) / MAX_AMPLITUDE).clamp(0.0, 1.0))
}
