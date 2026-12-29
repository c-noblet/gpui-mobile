// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Runtime permissions. The dialog is asked from a `GpuiRequestActivity`.

use super::rules::{self, granted, must_ask, refused};
use super::{Permission, PermissionStatus, ServiceStatus};
use crate::android::java::{self, JavaResult, has_permission, system_service};
use crate::android::request::{self, Answer};
use jni::Env;
use jni::objects::{JObject, JString, JValue};

const OVERLAY_SETTINGS: &str = "android.settings.action.MANAGE_OVERLAY_PERMISSION";
const APP_SETTINGS: &str = "android.settings.APPLICATION_DETAILS_SETTINGS";

fn held(
    env: &mut Env<'_>,
    activity: &JObject<'_>,
    permission: Permission,
    names: &[&str],
) -> JavaResult<Option<PermissionStatus>> {
    // The overlay right is a setting, not a runtime permission.
    if permission == Permission::SystemAlertWindow {
        let allowed = env
            .call_static_method(
                jni::jni_str!("android/provider/Settings"),
                jni::jni_str!("canDrawOverlays"),
                jni::jni_sig!("(Landroid/content/Context;)Z"),
                &[JValue::Object(activity)],
            )?
            .z()?;
        return Ok(allowed.then_some(PermissionStatus::Granted));
    }
    let grants = names
        .iter()
        .map(|name| java::in_frame(env, |env| has_permission(env, activity, name)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(granted(&grants))
}

/// Each permission with its Android names and what is held of it now.
type Held = Vec<(Permission, Vec<&'static str>, Option<PermissionStatus>)>;

fn holdings(permissions: &[Permission]) -> Result<Held, String> {
    java::call(|env, activity| {
        let sdk = java::sdk_int(env)?;
        permissions
            .iter()
            .map(|&permission| {
                let names = rules::names(permission, sdk);
                let status = held(env, activity, permission, &names)?;
                Ok((permission, names, status))
            })
            .collect()
    })
}

pub(super) fn check_permission(permission: Permission) -> Result<PermissionStatus, String> {
    let held = holdings(&[permission])?;
    let status = held.first().and_then(|held| held.2);
    Ok(status.unwrap_or(PermissionStatus::Denied))
}

pub(super) fn request_permission(permission: Permission) -> Result<PermissionStatus, String> {
    let statuses = request_permissions(&[permission])?;
    Ok(statuses
        .first()
        .map_or(PermissionStatus::Denied, |status| status.1))
}

pub(super) fn request_permissions(
    permissions: &[Permission],
) -> Result<Vec<(Permission, PermissionStatus)>, String> {
    let current = holdings(permissions)?;
    let mut ask: Vec<&'static str> = Vec::new();
    for (permission, names, status) in &current {
        if must_ask(*permission, *status) && *permission != Permission::SystemAlertWindow {
            ask.extend(
                names
                    .iter()
                    .filter(|name| !ask.contains(name))
                    .collect::<Vec<_>>(),
            );
        }
    }
    let overlay = current.iter().any(|(permission, _, status)| {
        *permission == Permission::SystemAlertWindow && status.is_none()
    });
    if overlay {
        open_settings(OVERLAY_SETTINGS)?;
    }
    let answered = match ask.is_empty() {
        true => false,
        false => ask_dialog(ask)?,
    };

    java::call(|env, activity| {
        current
            .iter()
            .map(|(permission, names, before)| {
                let status = match held(env, activity, *permission, names)? {
                    Some(status) => status,
                    // The user answers this one in the settings, later.
                    None if *permission == Permission::SystemAlertWindow => {
                        PermissionStatus::Denied
                    }
                    None => refused(
                        answered && before.is_none(),
                        rationale(env, activity, names)?,
                    ),
                };
                Ok((*permission, status))
            })
            .collect()
    })
}

/// Shows Android's dialog and waits. `false` when it was interrupted.
fn ask_dialog(names: Vec<&'static str>) -> Result<bool, String> {
    let answer = request::wait(request::ACTIVITY, move |env, screen| {
        let empty = env.new_string("")?;
        let array = env.new_object_type_array::<JString>(names.len(), &empty)?;
        for (index, name) in names.iter().enumerate() {
            java::in_frame(env, |env| {
                let name = env.new_string(name)?;
                array.set_element(env, index, &name)?;
                Ok(())
            })?;
        }
        env.call_method(
            screen,
            jni::jni_str!("requestPermissions"),
            jni::jni_sig!("([Ljava/lang/String;I)V"),
            &[JValue::Object(&array), JValue::Int(request::REQUEST_CODE)],
        )?;
        Ok(())
    })?;
    Ok(matches!(answer, Answer::Permissions { answered: true }))
}

/// `shouldShowRequestPermissionRationale` for any of `names`.
fn rationale(env: &mut Env<'_>, activity: &JObject<'_>, names: &[&str]) -> JavaResult<bool> {
    for name in names {
        let shown = java::in_frame(env, |env| {
            let name = env.new_string(name)?;
            Ok(env
                .call_method(
                    activity,
                    jni::jni_str!("shouldShowRequestPermissionRationale"),
                    jni::jni_sig!("(Ljava/lang/String;)Z"),
                    &[JValue::Object(&name)],
                )?
                .z()?)
        })?;
        if shown {
            return Ok(true);
        }
    }
    Ok(false)
}

pub(super) fn should_show_request_rationale(permission: Permission) -> Result<bool, String> {
    java::call(|env, activity| {
        let names = rules::names(permission, java::sdk_int(env)?);
        rationale(env, activity, &names)
    })
}

pub(super) fn service_status(permission: Permission) -> Result<ServiceStatus, String> {
    let enabled = match permission {
        Permission::LocationWhenInUse | Permission::LocationAlways => java::call(location_enabled),
        Permission::Bluetooth => java::call(bluetooth_enabled),
        Permission::Camera
        | Permission::Microphone
        | Permission::Contacts
        | Permission::Calendar
        | Permission::Reminders
        | Permission::Photos
        | Permission::MediaLibrary
        | Permission::Sensors
        | Permission::Notification
        | Permission::Storage
        | Permission::Speech
        | Permission::AppTrackingTransparency
        | Permission::SystemAlertWindow
        | Permission::InstallPackages
        | Permission::AccessNotificationPolicy
        | Permission::Phone
        | Permission::Sms
        | Permission::Videos
        | Permission::Audio => return Ok(ServiceStatus::NotApplicable),
    }?;
    Ok(if enabled {
        ServiceStatus::Enabled
    } else {
        ServiceStatus::Disabled
    })
}

fn location_enabled(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<bool> {
    let manager = system_service(env, activity, "location")?;
    for provider in ["gps", "network"] {
        let provider = env.new_string(provider)?;
        let enabled = env
            .call_method(
                &manager,
                jni::jni_str!("isProviderEnabled"),
                jni::jni_sig!("(Ljava/lang/String;)Z"),
                &[JValue::Object(&provider)],
            )?
            .z()?;
        if enabled {
            return Ok(true);
        }
    }
    Ok(false)
}

fn bluetooth_enabled(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<bool> {
    let manager = system_service(env, activity, "bluetooth")?;
    let adapter = env
        .call_method(
            &manager,
            jni::jni_str!("getAdapter"),
            jni::jni_sig!("()Landroid/bluetooth/BluetoothAdapter;"),
            &[],
        )?
        .l()?;
    if adapter.is_null() {
        return Ok(false);
    }
    Ok(env
        .call_method(
            &adapter,
            jni::jni_str!("isEnabled"),
            jni::jni_sig!("()Z"),
            &[],
        )?
        .z()?)
}

/// A page of the system settings about this app.
fn open_settings(action: &str) -> Result<bool, String> {
    java::call(|env, activity| {
        let app = format!("package:{}", java::package_name(env, activity)?);
        let intent = java::view_intent(env, &app)?;
        let action = env.new_string(action)?;
        env.call_method(
            &intent,
            jni::jni_str!("setAction"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
            &[JValue::Object(&action)],
        )?;
        Ok(java::start_activity(env, activity, &intent))
    })
}

pub(super) fn open_app_settings() -> Result<bool, String> {
    open_settings(APP_SETTINGS)
}
