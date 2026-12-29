// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `ClipboardManager`. What the clipboard holds never reaches a log.

use crate::android::java::{self, JavaResult, opt_string, system_service};
use android_activity::AndroidApp;
use jni::Env;
use jni::objects::{JObject, JValue};

/// Android 8 builds a `Handler` in the manager's constructor, so it needs a Java
/// `Looper`, which GPUI's and background threads do not have.
fn manager<'local>(env: &mut Env<'local>, activity: &JObject<'_>) -> JavaResult<JObject<'local>> {
    let manager = system_service(env, activity, "clipboard");
    if manager.is_ok() {
        return manager;
    }
    env.exception_clear();
    prepare_looper(env)?;
    system_service(env, activity, "clipboard")
}

/// Gives this thread a `Looper`. It is never run: only clipboard listeners would
/// need it, and none is registered here.
fn prepare_looper(env: &mut Env<'_>) -> JavaResult<()> {
    let looper = env
        .call_static_method(
            jni::jni_str!("android/os/Looper"),
            jni::jni_str!("myLooper"),
            jni::jni_sig!("()Landroid/os/Looper;"),
            &[],
        )?
        .l()?;
    if looper.is_null() {
        env.call_static_method(
            jni::jni_str!("android/os/Looper"),
            jni::jni_str!("prepare"),
            jni::jni_sig!("()V"),
            &[],
        )?;
    }
    Ok(())
}

/// Builds the manager on the UI thread, where Android keeps it for the Activity,
/// so that later calls find it with the UI thread's `Looper`. Nothing waits for it.
pub(crate) fn prime(app: &AndroidApp) {
    app.run_on_java_main_thread(Box::new(|| {
        if let Err(error) = java::call(|env, activity| manager(env, activity).map(drop)) {
            log::warn!("clipboard: {error}");
        }
    }));
}

pub(super) fn set_text(text: &str) -> Result<(), String> {
    java::call(|env, activity| {
        let manager = manager(env, activity)?;
        let label = env.new_string("text")?;
        let text = env.new_string(text)?;
        let clip = env
            .call_static_method(
                jni::jni_str!("android/content/ClipData"),
                jni::jni_str!("newPlainText"),
                jni::jni_sig!(
                    "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"
                ),
                &[JValue::Object(&label), JValue::Object(&text)],
            )?
            .l()?;
        env.call_method(
            &manager,
            jni::jni_str!("setPrimaryClip"),
            jni::jni_sig!("(Landroid/content/ClipData;)V"),
            &[JValue::Object(&clip)],
        )?;
        Ok(())
    })
}

/// The text of the first item, or `None` when the clipboard holds no text.
fn primary_text(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<Option<String>> {
    let manager = manager(env, activity)?;
    let clip = env
        .call_method(
            &manager,
            jni::jni_str!("getPrimaryClip"),
            jni::jni_sig!("()Landroid/content/ClipData;"),
            &[],
        )?
        .l()?;
    if clip.is_null() {
        return Ok(None);
    }
    let count = env
        .call_method(
            &clip,
            jni::jni_str!("getItemCount"),
            jni::jni_sig!("()I"),
            &[],
        )?
        .i()?;
    if count == 0 {
        return Ok(None);
    }
    let item = env
        .call_method(
            &clip,
            jni::jni_str!("getItemAt"),
            jni::jni_sig!("(I)Landroid/content/ClipData$Item;"),
            &[JValue::Int(0)],
        )?
        .l()?;
    let text = env
        .call_method(
            &item,
            jni::jni_str!("getText"),
            jni::jni_sig!("()Ljava/lang/CharSequence;"),
            &[],
        )?
        .l()?;
    if text.is_null() {
        return Ok(None);
    }
    let text = env
        .call_method(
            &text,
            jni::jni_str!("toString"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    Ok(opt_string(env, &text))
}

pub(super) fn get_text() -> Result<Option<String>, String> {
    java::call(|env, activity| Ok(primary_text(env, activity)?.filter(|text| !text.is_empty())))
}

pub(super) fn has_text() -> Result<bool, String> {
    java::call(|env, activity| Ok(primary_text(env, activity)?.is_some()))
}
