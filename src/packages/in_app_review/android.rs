// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Play Store pages. There is no in-app sheet: it would need Play's own library.

use crate::android::java::{self, JavaResult, start_activity, view_intent};
use jni::Env;
use jni::objects::{JObject, JValue};

const PLAY_STORE: &str = "com.android.vending";

pub(super) fn is_available() -> Result<bool, String> {
    java::call(|env, activity| {
        let manager = java::package_manager(env, activity)?;
        let name = env.new_string(PLAY_STORE)?;
        let info = env.call_method(
            &manager,
            jni::jni_str!("getPackageInfo"),
            jni::jni_sig!("(Ljava/lang/String;I)Landroid/content/pm/PackageInfo;"),
            &[JValue::Object(&name), JValue::Int(0)],
        );
        // `NameNotFoundException`: not installed.
        let installed = info.is_ok();
        env.exception_clear();
        Ok(installed)
    })
}

/// The store's app, or its web page without it.
fn open(env: &mut Env<'_>, activity: &JObject<'_>, app_id: &str) -> JavaResult<bool> {
    let store = view_intent(env, &format!("market://details?id={app_id}"))?;
    if start_activity(env, activity, &store) {
        return Ok(true);
    }
    let page = format!("https://play.google.com/store/apps/details?id={app_id}");
    let web = view_intent(env, &page)?;
    Ok(start_activity(env, activity, &web))
}

pub(super) fn request_review() -> Result<(), String> {
    java::call(|env, activity| {
        let app_id = java::package_name(env, activity)?;
        match open(env, activity, &app_id)? {
            true => Ok(()),
            false => Err("Failed to launch review flow".into()),
        }
    })
}

pub(super) fn open_store_listing(app_id: &str) -> Result<(), String> {
    java::call(|env, activity| match open(env, activity, app_id)? {
        true => Ok(()),
        false => Err("Failed to open store listing".into()),
    })
}
