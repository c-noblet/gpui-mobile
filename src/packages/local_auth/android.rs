// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Biometrics. The prompt is shown by `GpuiAuthActivity`.

use super::codes::auth_result;
use super::{AuthResult, BiometricType};
use crate::android::java::{self, JavaResult, system_service};
use crate::android::request::{self, Answer};
use jni::Env;
use jni::objects::{JObject, JValue};
use std::ffi::c_void;

const ACTIVITY: &str = "io.github.c_noblet.gpui_pocket.GpuiAuthActivity";
const TITLE: &str = "Authentication Required";
const CANCEL: &str = "Cancel";
/// The first API level with a `BiometricManager`.
const MANAGER_SDK: i32 = 29;

fn has_feature(env: &mut Env<'_>, activity: &JObject<'_>, name: &str) -> JavaResult<bool> {
    let manager = java::package_manager(env, activity)?;
    let name = env.new_string(name)?;
    Ok(env
        .call_method(
            &manager,
            jni::jni_str!("hasSystemFeature"),
            jni::jni_sig!("(Ljava/lang/String;)Z"),
            &[JValue::Object(&name)],
        )?
        .z()?)
}

/// `BiometricManager.canAuthenticate`, or `None` before Android 10.
fn manager_status(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<Option<i32>> {
    if java::sdk_int(env)? < MANAGER_SDK {
        return Ok(None);
    }
    let manager = system_service(env, activity, "biometric")?;
    Ok(Some(
        env.call_method(
            &manager,
            jni::jni_str!("canAuthenticate"),
            jni::jni_sig!("()I"),
            &[],
        )?
        .i()?,
    ))
}

fn supported(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<bool> {
    match manager_status(env, activity)? {
        // Neither unavailable nor absent hardware.
        Some(status) => Ok(status != 1 && status != 12),
        None => has_feature(env, activity, "android.hardware.fingerprint"),
    }
}

pub(super) fn is_device_supported() -> Result<bool, String> {
    java::call(supported)
}

pub(super) fn can_authenticate() -> Result<bool, String> {
    java::call(|env, activity| Ok(manager_status(env, activity)? == Some(0)))
}

pub(super) fn get_available_biometrics() -> Result<Vec<BiometricType>, String> {
    java::call(|env, activity| {
        let features = [
            ("android.hardware.fingerprint", BiometricType::Fingerprint),
            ("android.hardware.biometrics.face", BiometricType::Face),
            ("android.hardware.biometrics.iris", BiometricType::Iris),
        ];
        let mut available = Vec::new();
        for (feature, kind) in features {
            if has_feature(env, activity, feature)? {
                available.push(kind);
            }
        }
        Ok(available)
    })
}

pub(super) fn authenticate(reason: &str) -> Result<AuthResult, String> {
    if !can_authenticate()? {
        return Ok(match is_device_supported()? {
            true => AuthResult::ErrorNotEnrolled,
            false => AuthResult::ErrorNotAvailable,
        });
    }
    let reason = match reason {
        "" => "Verify your identity",
        reason => reason,
    }
    .to_owned();
    let answer = request::wait(ACTIVITY, move |env, screen| {
        let title = env.new_string(TITLE)?;
        let reason = env.new_string(&reason)?;
        let cancel = env.new_string(CANCEL)?;
        env.call_method(
            screen,
            jni::jni_str!("gpuiAuthenticate"),
            jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"),
            &[
                JValue::Object(&title),
                JValue::Object(&reason),
                JValue::Object(&cancel),
            ],
        )?;
        Ok(())
    })?;
    match answer {
        Answer::Prompt { error } => Ok(auth_result(error)),
        Answer::Cancelled => Ok(AuthResult::ErrorUserCancelled),
        Answer::Result { .. } | Answer::Permissions { .. } | Answer::Failed(_) => {
            Ok(AuthResult::ErrorOther)
        }
    }
}

/// `GpuiAuthActivity.onCreate`.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiAuthActivity_nativeCreated(
    env: *mut c_void,
    screen: *mut c_void,
    restored: bool,
) {
    request::created(env, screen, restored);
}

/// The prompt's callback.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiAuthActivity_nativeAnswered(
    env: *mut c_void,
    screen: *mut c_void,
    error: i32,
) {
    request::prompt_answered(env, screen, error);
}

/// `GpuiAuthActivity.onDestroy`, when it is finishing.
///
/// # Safety
/// Called by JNI on the UI thread with the Activity.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn Java_io_github_c_1noblet_gpui_1pocket_GpuiAuthActivity_nativeDestroyed(
    env: *mut c_void,
    screen: *mut c_void,
) {
    request::destroyed(env, screen);
}
