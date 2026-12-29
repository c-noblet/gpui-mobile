// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! The link in the Activity's intent.

use crate::android::java::{self, opt_string};
use std::sync::Mutex;

static LATEST_LINK: Mutex<Option<String>> = Mutex::new(None);

fn latest() -> std::sync::MutexGuard<'static, Option<String>> {
    LATEST_LINK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub(super) fn get_initial_link() -> Result<Option<String>, String> {
    let link = java::call(|env, activity| {
        let intent = env
            .call_method(
                activity,
                jni::jni_str!("getIntent"),
                jni::jni_sig!("()Landroid/content/Intent;"),
                &[],
            )?
            .l()?;
        if intent.is_null() {
            return Ok(None);
        }
        let action = crate::android::import::string_of(env, &intent, jni::jni_str!("getAction"))?;
        let viewed = matches!(
            action.as_deref(),
            Some("android.intent.action.VIEW" | "android.intent.action.MAIN")
        );
        if !viewed {
            return Ok(None);
        }
        let data = env
            .call_method(
                &intent,
                jni::jni_str!("getDataString"),
                jni::jni_sig!("()Ljava/lang/String;"),
                &[],
            )?
            .l()?;
        Ok(opt_string(env, &data).filter(|link| !link.is_empty()))
    })?;
    if link.is_some() {
        latest().clone_from(&link);
    }
    Ok(link)
}

/// A link that reached the running app.
pub(super) fn received(url: &str) {
    *latest() = Some(url.into());
}

pub(super) fn get_latest_link() -> Option<String> {
    latest().clone()
}
