// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `LocationManager`. A position never reaches a log.

use super::{LocationAccuracy, LocationSettings, Position};
use crate::android::java::{self, JavaResult, has_permission, system_service};
use crate::android::jni as jni_helpers;
use crate::android::request;
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use parking_lot::Mutex;
use std::ffi::c_void;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc;
use std::time::Duration;

const LISTENER: &str = "io.github.c_noblet.gpui_pocket.GpuiLocationListener";
const TIMEOUT: Duration = Duration::from_secs(30);
const FINE: &str = "android.permission.ACCESS_FINE_LOCATION";
const COARSE: &str = "android.permission.ACCESS_COARSE_LOCATION";
const GPS: &str = "gps";
const NETWORK: &str = "network";
const PASSIVE: &str = "passive";

type Waiting = (i64, mpsc::Sender<Result<Position, String>>);

/// The requests that wait for an update.
static WAITING: Mutex<Vec<Waiting>> = Mutex::new(Vec::new());
static LAST_REQUEST: AtomicI64 = AtomicI64::new(0);

/// Whether the precise permission is held; an error when no location one is.
fn precise(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<bool> {
    if has_permission(env, activity, FINE)? {
        return Ok(true);
    }
    if has_permission(env, activity, COARSE)? {
        return Ok(false);
    }
    Err("the location permission is not granted: request Permission::LocationWhenInUse".into())
}

fn enabled(env: &mut Env<'_>, manager: &JObject<'_>, provider: &str) -> JavaResult<bool> {
    let provider = env.new_string(provider)?;
    let enabled = env
        .call_method(
            manager,
            jni::jni_str!("isProviderEnabled"),
            jni::jni_sig!("(Ljava/lang/String;)Z"),
            &[JValue::Object(&provider)],
        )
        .and_then(|enabled| enabled.z());
    // A provider the device does not have is not an enabled one.
    if enabled.is_err() {
        env.exception_clear();
    }
    Ok(enabled.unwrap_or(false))
}

pub(super) fn is_location_service_enabled() -> Result<bool, String> {
    java::call(|env, activity| {
        let manager = system_service(env, activity, "location")?;
        Ok(enabled(env, &manager, GPS)? || enabled(env, &manager, NETWORK)?)
    })
}

/// GPS first for the high accuracies, the network first otherwise. GPS needs the
/// precise permission.
fn providers(accuracy: LocationAccuracy, precise: bool) -> Vec<&'static str> {
    let mut providers = match accuracy {
        LocationAccuracy::Lowest | LocationAccuracy::Low | LocationAccuracy::Medium => {
            vec![NETWORK, GPS, PASSIVE]
        }
        LocationAccuracy::High | LocationAccuracy::Best | LocationAccuracy::BestForNavigation => {
            vec![GPS, NETWORK, PASSIVE]
        }
    };
    providers.retain(|&provider| precise || provider != GPS);
    providers
}

type Listener = (Global<JObject<'static>>, Global<JObject<'static>>);

/// Asks for one update and returns the manager and the listener.
fn listen(request: i64, accuracy: LocationAccuracy) -> Result<Listener, String> {
    java::call(|env, activity| {
        let precise = precise(env, activity)?;
        let manager = system_service(env, activity, "location")?;
        let mut chosen = None;
        for provider in providers(accuracy, precise) {
            if enabled(env, &manager, provider)? {
                chosen = Some(provider);
                break;
            }
        }
        let provider = env.new_string(chosen.ok_or("no location provider is enabled")?)?;
        let class = jni_helpers::load_class(env, activity, LISTENER)?;
        let listener = env.new_object(&class, jni::jni_sig!("(J)V"), &[JValue::Long(request)])?;
        let looper = env
            .call_static_method(
                jni::jni_str!("android/os/Looper"),
                jni::jni_str!("getMainLooper"),
                jni::jni_sig!("()Landroid/os/Looper;"),
                &[],
            )?
            .l()?;
        env.call_method(
            &manager,
            jni::jni_str!("requestSingleUpdate"),
            jni::jni_sig!(
                "(Ljava/lang/String;Landroid/location/LocationListener;Landroid/os/Looper;)V"
            ),
            &[
                JValue::Object(&provider),
                JValue::Object(&listener),
                JValue::Object(&looper),
            ],
        )?;
        Ok((
            env.new_global_ref(&manager)?,
            env.new_global_ref(&listener)?,
        ))
    })
}

fn stop((manager, listener): &Listener) {
    let stopped = java::call(|env, _| {
        env.call_method(
            manager,
            jni::jni_str!("removeUpdates"),
            jni::jni_sig!("(Landroid/location/LocationListener;)V"),
            &[JValue::Object(listener)],
        )?;
        Ok(())
    });
    if let Err(error) = stopped {
        log::warn!("location: could not stop the updates: {error}");
    }
}

pub(super) fn get_current_position(settings: &LocationSettings) -> Result<Position, String> {
    request::refuse_blocking()?;
    let request = LAST_REQUEST.fetch_add(1, Ordering::Relaxed);
    let (sender, receiver) = mpsc::channel();
    WAITING.lock().push((request, sender));
    let answer = listen(request, settings.accuracy).and_then(|listener| {
        receiver.recv_timeout(TIMEOUT).unwrap_or_else(|_| {
            stop(&listener);
            Err("no position within 30 seconds".into())
        })
    });
    WAITING.lock().retain(|waiting| waiting.0 != request);
    answer
}

fn value(
    env: &mut Env<'_>,
    location: &JObject<'_>,
    method: &jni::strings::JNIStr,
) -> JavaResult<f64> {
    Ok(env
        .call_method(location, method, jni::jni_sig!("()D"), &[])?
        .d()?)
}

/// A `float` of a `Location`, or 0 when it has none.
fn optional(
    env: &mut Env<'_>,
    location: &JObject<'_>,
    has: &jni::strings::JNIStr,
    get: &jni::strings::JNIStr,
) -> JavaResult<f64> {
    if !env
        .call_method(location, has, jni::jni_sig!("()Z"), &[])?
        .z()?
    {
        return Ok(0.0);
    }
    Ok(f64::from(
        env.call_method(location, get, jni::jni_sig!("()F"), &[])?
            .f()?,
    ))
}

fn time(env: &mut Env<'_>, location: &JObject<'_>) -> JavaResult<i64> {
    Ok(env
        .call_method(
            location,
            jni::jni_str!("getTime"),
            jni::jni_sig!("()J"),
            &[],
        )?
        .j()?)
}

fn position(env: &mut Env<'_>, location: &JObject<'_>) -> JavaResult<Position> {
    let has_altitude = env
        .call_method(
            location,
            jni::jni_str!("hasAltitude"),
            jni::jni_sig!("()Z"),
            &[],
        )?
        .z()?;
    Ok(Position {
        latitude: value(env, location, jni::jni_str!("getLatitude"))?,
        longitude: value(env, location, jni::jni_str!("getLongitude"))?,
        altitude: if has_altitude {
            value(env, location, jni::jni_str!("getAltitude"))?
        } else {
            0.0
        },
        accuracy: optional(
            env,
            location,
            jni::jni_str!("hasAccuracy"),
            jni::jni_str!("getAccuracy"),
        )?,
        speed: optional(
            env,
            location,
            jni::jni_str!("hasSpeed"),
            jni::jni_str!("getSpeed"),
        )?,
        speed_accuracy: optional(
            env,
            location,
            jni::jni_str!("hasSpeedAccuracy"),
            jni::jni_str!("getSpeedAccuracyMetersPerSecond"),
        )?,
        heading: optional(
            env,
            location,
            jni::jni_str!("hasBearing"),
            jni::jni_str!("getBearing"),
        )?,
        heading_accuracy: optional(
            env,
            location,
            jni::jni_str!("hasBearingAccuracy"),
            jni::jni_str!("getBearingAccuracyDegrees"),
        )?,
        timestamp: u64::try_from(time(env, location)?).unwrap_or(0),
    })
}

/// The most recent position any provider kept.
pub(super) fn get_last_known_position() -> Result<Option<Position>, String> {
    java::call(|env, activity| {
        let precise = precise(env, activity)?;
        let manager = system_service(env, activity, "location")?;
        let mut best: Option<Position> = None;
        for provider in providers(LocationAccuracy::High, precise) {
            let last = java::in_frame(env, |env| {
                let provider = env.new_string(provider)?;
                let location = env
                    .call_method(
                        &manager,
                        jni::jni_str!("getLastKnownLocation"),
                        jni::jni_sig!("(Ljava/lang/String;)Landroid/location/Location;"),
                        &[JValue::Object(&provider)],
                    )?
                    .l()?;
                match location.is_null() {
                    true => Ok(None),
                    false => position(env, &location).map(Some),
                }
            })?;
            best = best
                .into_iter()
                .chain(last)
                .max_by_key(|position| position.timestamp);
        }
        Ok(best)
    })
}

/// `GpuiLocationListener.onLocationChanged`.
///
/// # Safety
/// Called by JNI on the UI thread with a live `Location`.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiLocationListener_nativeLocation(
    _env: *mut c_void,
    _listener: *mut c_void,
    request: i64,
    location: *mut c_void,
) {
    let read = jni_helpers::with_env(|env| {
        // SAFETY: JNI hands a live local reference for the length of the native call.
        let location = unsafe { JObject::from_raw(env, location.cast()) };
        java::in_frame(env, |env| position(env, &location))
    });
    let waiting = WAITING.lock();
    if let Some((_, sender)) = waiting.iter().find(|waiting| waiting.0 == request) {
        // The receiver goes only after its entry is removed.
        let _ = sender.send(read);
    }
}
