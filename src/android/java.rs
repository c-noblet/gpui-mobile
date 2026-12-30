//! Calls into Java without a class of ours: one local reference frame per call, and a
//! failure comes back as an error that carries the Java exception.
//!
//! An app calls Android the same way. It adds `jni = "0.22"`, the version these signatures
//! name, to its Android dependencies: the `jni_str!` and `jni_sig!` macros need the crate
//! there.
//!
//! ```ignore
//! use gpui_pocket::android::java;
//!
//! let package = java::call(|env, activity| {
//!     let name = env
//!         .call_method(
//!             activity,
//!             jni::jni_str!("getPackageName"),
//!             jni::jni_sig!("()Ljava/lang/String;"),
//!             &[],
//!         )?
//!         .l()?;
//!     Ok(gpui_pocket::android::jni::get_string(env, &name))
//! })?; // Err("java.lang.SecurityException: ...") when Java throws
//! ```

#![allow(
    dead_code,
    reason = "which helpers are used depends on the Packages enabled"
)]

use super::jni::{self as jni_helpers, take_exception};
use jni::Env;
use jni::objects::{JClass, JObject, JObjectArray, JString, JValue};
use jni::refs::Global;
use std::path::PathBuf;
use std::sync::OnceLock;

/// Why a call failed. `?` turns a `jni` error or a message into one.
#[derive(Debug)]
#[non_exhaustive]
pub enum JavaError {
    /// A `jni` call failed, a thrown Java exception included.
    Jni(jni::errors::Error),
    /// What the code that called Java says went wrong.
    Message(String),
}

/// What the closures of [`call`] and [`with_application`] return.
pub type JavaResult<T> = Result<T, JavaError>;

/// The message, for a failure that left no Java exception.
impl std::fmt::Display for JavaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Jni(error) => error.fmt(f),
            Self::Message(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for JavaError {}

impl From<jni::errors::Error> for JavaError {
    fn from(error: jni::errors::Error) -> Self {
        Self::Jni(error)
    }
}

impl From<String> for JavaError {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

impl From<&str> for JavaError {
    fn from(message: &str) -> Self {
        Self::Message(message.into())
    }
}

/// Runs `f` on this thread with the current Activity. A Java exception is cleared and
/// comes back as the error, `class: message`.
pub fn call<T>(f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<T>) -> Result<T, String> {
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
    result.map_err(|failure| take_exception(env).unwrap_or_else(|| failure.to_string()))
}

/// [`call`] with the application context, for work that may outlive the Activity.
pub fn with_application<T>(
    f: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<T>,
) -> Result<T, String> {
    jni_helpers::with_env(|env| {
        in_frame(env, |env| {
            let context = application_context(env)?;
            f(env, &context)
        })
    })
}

/// The process's `Application`, kept from the first Activity GPUI ran in.
static APPLICATION: OnceLock<Global<JObject<'static>>> = OnceLock::new();

/// Keeps the application context of `context`, once per process.
pub(crate) fn remember_application(env: &mut Env<'_>, context: &JObject<'_>) -> JavaResult<()> {
    if APPLICATION.get().is_some() {
        return Ok(());
    }
    let application = env
        .call_method(
            context,
            jni::jni_str!("getApplicationContext"),
            jni::jni_sig!("()Landroid/content/Context;"),
            &[],
        )?
        .l()?;
    let application = env.new_global_ref(&application)?;
    // A thread that got here first kept the same object.
    let _ = APPLICATION.set(application);
    Ok(())
}

/// The application context, as a local reference. It stays valid when the Activity is
/// gone, in a background job for example. It is an error in a process where no GPUI
/// Activity has started yet.
pub fn application_context<'local>(env: &mut Env<'local>) -> JavaResult<JObject<'local>> {
    if APPLICATION.get().is_none() {
        let activity = jni_helpers::activity(env)?;
        remember_application(env, &activity)?;
    }
    let application = APPLICATION.get().ok_or("no application context yet")?;
    Ok(env.new_local_ref(application)?)
}

/// `context.getCacheDir()`, the app's cache directory.
pub fn cache_dir(env: &mut Env<'_>, context: &JObject<'_>) -> JavaResult<PathBuf> {
    let directory = env
        .call_method(
            context,
            jni::jni_str!("getCacheDir"),
            jni::jni_sig!("()Ljava/io/File;"),
            &[],
        )?
        .l()?;
    let path = env
        .call_method(
            &directory,
            jni::jni_str!("getAbsolutePath"),
            jni::jni_sig!("()Ljava/lang/String;"),
            &[],
        )?
        .l()?;
    let path = opt_string(env, &path).ok_or("the app has no cache directory")?;
    Ok(path.into())
}

/// A class of the app, such as `com.example.Listener`, through the class loader of
/// `context`: a native thread's `FindClass` only sees the framework's classes.
pub fn load_class<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
    name: &str,
) -> JavaResult<JClass<'local>> {
    Ok(jni_helpers::load_class(env, context, name)?)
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
