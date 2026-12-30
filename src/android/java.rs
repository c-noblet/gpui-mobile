//! Calls into Java without a class of ours: one local reference frame per call, and a
//! failure comes back as an error that carries the Java exception.

#![allow(
    dead_code,
    reason = "which helpers are used depends on the Packages enabled"
)]

use super::jni::{self as jni_helpers, take_exception};
use jni::Env;
use jni::objects::{JObject, JObjectArray, JString, JValue};

/// Why a call failed. `?` turns a `jni` error or a message into one.
pub(crate) enum Failure {
    Jni(jni::errors::Error),
    Message(String),
}

pub(crate) type JavaResult<T> = Result<T, Failure>;

impl Failure {
    /// The message, for a failure that left no Java exception.
    pub(crate) fn message(self) -> String {
        match self {
            Self::Jni(error) => error.to_string(),
            Self::Message(message) => message,
        }
    }
}

impl From<jni::errors::Error> for Failure {
    fn from(error: jni::errors::Error) -> Self {
        Self::Jni(error)
    }
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

impl From<&str> for Failure {
    fn from(message: &str) -> Self {
        Self::Message(message.into())
    }
}

/// Runs `f` on this thread with the current Activity.
pub(crate) fn call<T>(
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<T>,
) -> Result<T, String> {
    jni_helpers::with_env(|env| {
        in_frame(env, |env| {
            let activity = jni_helpers::activity(env)?;
            f(env, &activity)
        })
    })
}

/// Runs `f` in its own local reference frame, so that a loop does not pile them up.
pub(crate) fn in_frame<T>(
    env: &mut Env<'_>,
    f: impl FnOnce(&mut Env<'_>) -> JavaResult<T>,
) -> Result<T, String> {
    let result = env.with_local_frame(32, f);
    result.map_err(|failure| take_exception(env).unwrap_or_else(|| failure.message()))
}

/// A Java `String`, or `None` for null.
pub(crate) fn opt_string(env: &mut Env<'_>, value: &JObject<'_>) -> Option<String> {
    (!value.is_null()).then(|| jni_helpers::get_string(env, value))
}

/// `context.getSystemService(name)`.
pub(crate) fn system_service<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
    name: &str,
) -> JavaResult<JObject<'local>> {
    let name = env.new_string(name)?;
    let service = env
        .call_method(
            context,
            jni::jni_str!("getSystemService"),
            jni::jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
            &[JValue::Object(&name)],
        )?
        .l()?;
    if service.is_null() {
        return Err("the system service is not available".into());
    }
    Ok(service)
}

/// An `Intent` to view `uri`, in a task of its own.
pub(crate) fn view_intent<'local>(env: &mut Env<'local>, uri: &str) -> JavaResult<JObject<'local>> {
    let uri = env.new_string(uri)?;
    let uri = env
        .call_static_method(
            jni::jni_str!("android/net/Uri"),
            jni::jni_str!("parse"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
            &[JValue::Object(&uri)],
        )?
        .l()?;
    let action = env.new_string("android.intent.action.VIEW")?;
    let intent = env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Ljava/lang/String;Landroid/net/Uri;)V"),
        &[JValue::Object(&action), JValue::Object(&uri)],
    )?;
    env.call_method(
        &intent,
        jni::jni_str!("addFlags"),
        jni::jni_sig!("(I)Landroid/content/Intent;"),
        &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)],
    )?;
    Ok(intent)
}

pub(crate) const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

/// Starts `intent`; `false` when no app takes it.
pub(crate) fn start_activity(
    env: &mut Env<'_>,
    context: &JObject<'_>,
    intent: &JObject<'_>,
) -> bool {
    let started = env
        .call_method(
            context,
            jni::jni_str!("startActivity"),
            jni::jni_sig!("(Landroid/content/Intent;)V"),
            &[JValue::Object(intent)],
        )
        .is_ok();
    if !started {
        env.exception_clear();
    }
    started
}

/// Restricts `intent` to the app `package`.
pub(crate) fn set_package(
    env: &mut Env<'_>,
    intent: &JObject<'_>,
    package: &str,
) -> JavaResult<()> {
    let package = env.new_string(package)?;
    env.call_method(
        intent,
        jni::jni_str!("setPackage"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&package)],
    )?;
    Ok(())
}

pub(crate) fn package_manager<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    Ok(env
        .call_method(
            context,
            jni::jni_str!("getPackageManager"),
            jni::jni_sig!("()Landroid/content/pm/PackageManager;"),
            &[],
        )?
        .l()?)
}

pub(crate) fn package_name(env: &mut Env<'_>, context: &JObject<'_>) -> JavaResult<String> {
    let name = env
        .call_method(
            context,
            jni::jni_str!("getPackageName"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    Ok(opt_string(env, &name).ok_or("the app has no package name")?)
}

/// `Build.VERSION.SDK_INT`.
pub(crate) fn sdk_int(env: &mut Env<'_>) -> JavaResult<i32> {
    Ok(env
        .get_static_field(
            jni::jni_str!("android/os/Build$VERSION"),
            jni::jni_str!("SDK_INT"),
            jni::jni_sig!("I"),
        )?
        .i()?)
}

/// Whether the app holds the permission `name`.
pub(crate) fn has_permission(
    env: &mut Env<'_>,
    context: &JObject<'_>,
    name: &str,
) -> JavaResult<bool> {
    let name = env.new_string(name)?;
    let result = env
        .call_method(
            context,
            jni::jni_str!("checkSelfPermission"),
            jni::jni_sig!("(Ljava/lang/String;)I"),
            &[JValue::Object(&name)],
        )?
        .i()?;
    // `PackageManager.PERMISSION_GRANTED`.
    Ok(result == 0)
}

pub(crate) fn new_intent<'local>(
    env: &mut Env<'local>,
    action: &str,
) -> JavaResult<JObject<'local>> {
    let action = env.new_string(action)?;
    Ok(env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&action)],
    )?)
}

pub(crate) fn set_type(env: &mut Env<'_>, intent: &JObject<'_>, mime: &str) -> JavaResult<()> {
    let mime = env.new_string(mime)?;
    env.call_method(
        intent,
        jni::jni_str!("setType"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&mime)],
    )?;
    Ok(())
}

pub(crate) fn add_category(
    env: &mut Env<'_>,
    intent: &JObject<'_>,
    category: &str,
) -> JavaResult<()> {
    let category = env.new_string(category)?;
    env.call_method(
        intent,
        jni::jni_str!("addCategory"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&category)],
    )?;
    Ok(())
}

pub(crate) fn add_flags(env: &mut Env<'_>, intent: &JObject<'_>, flags: i32) -> JavaResult<()> {
    env.call_method(
        intent,
        jni::jni_str!("addFlags"),
        jni::jni_sig!("(I)Landroid/content/Intent;"),
        &[JValue::Int(flags)],
    )?;
    Ok(())
}

pub(crate) fn put_bool(
    env: &mut Env<'_>,
    intent: &JObject<'_>,
    key: &str,
    value: bool,
) -> JavaResult<()> {
    let key = env.new_string(key)?;
    env.call_method(
        intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;Z)Landroid/content/Intent;"),
        &[JValue::Object(&key), JValue::Bool(value)],
    )?;
    Ok(())
}

pub(crate) fn put_int(
    env: &mut Env<'_>,
    intent: &JObject<'_>,
    key: &str,
    value: i32,
) -> JavaResult<()> {
    let key = env.new_string(key)?;
    env.call_method(
        intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;I)Landroid/content/Intent;"),
        &[JValue::Object(&key), JValue::Int(value)],
    )?;
    Ok(())
}

pub(crate) fn put_string(
    env: &mut Env<'_>,
    intent: &JObject<'_>,
    key: &str,
    value: &str,
) -> JavaResult<()> {
    let key = env.new_string(key)?;
    let value = env.new_string(value)?;
    env.call_method(
        intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&key), JValue::Object(&value)],
    )?;
    Ok(())
}

/// A Java `String[]`.
pub(crate) fn string_array<'local>(
    env: &mut Env<'local>,
    values: &[&str],
) -> JavaResult<JObjectArray<'local, JString<'local>>> {
    let empty = env.new_string("")?;
    let array = env.new_object_type_array::<JString>(values.len(), &empty)?;
    for (index, value) in values.iter().enumerate() {
        in_frame(env, |env| {
            let value = env.new_string(value)?;
            array.set_element(env, index, &value)?;
            Ok(())
        })?;
    }
    Ok(array)
}
