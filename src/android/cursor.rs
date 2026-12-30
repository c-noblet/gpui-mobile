//! Rows of a `ContentResolver` query. What they hold never reaches a log.

use super::java::{self, JavaResult, opt_string};
use jni::Env;
use jni::objects::{JObject, JValue};

pub(crate) fn parse_uri<'local>(env: &mut Env<'local>, uri: &str) -> JavaResult<JObject<'local>> {
    let uri = env.new_string(uri)?;
    Ok(env
        .call_static_method(
            jni::jni_str!("android/net/Uri"),
            jni::jni_str!("parse"),
            jni::jni_sig!("(Ljava/lang/String;)Landroid/net/Uri;"),
            &[JValue::Object(&uri)],
        )?
        .l()?)
}

pub(crate) fn resolver<'local>(
    env: &mut Env<'local>,
    context: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    Ok(env
        .call_method(
            context,
            jni::jni_str!("getContentResolver"),
            jni::jni_sig!("()Landroid/content/ContentResolver;"),
            &[],
        )?
        .l()?)
}

pub(crate) struct Query<'a> {
    pub(crate) uri: &'a str,
    pub(crate) columns: &'a [&'a str],
    pub(crate) selection: Option<&'a str>,
    pub(crate) arguments: &'a [&'a str],
    pub(crate) order: Option<&'a str>,
}

/// One value per row, each read in its own local reference frame.
pub(crate) fn rows<T>(
    env: &mut Env<'_>,
    context: &JObject<'_>,
    query: &Query<'_>,
    mut row: impl FnMut(&mut Env<'_>, &Row<'_>) -> JavaResult<T>,
) -> JavaResult<Vec<T>> {
    let resolver = resolver(env, context)?;
    let uri = parse_uri(env, query.uri)?;
    let columns = java::string_array(env, query.columns)?;
    let selection = match query.selection {
        Some(selection) => JObject::from(env.new_string(selection)?),
        None => JObject::null(),
    };
    let arguments = java::string_array(env, query.arguments)?;
    let order = match query.order {
        Some(order) => JObject::from(env.new_string(order)?),
        None => JObject::null(),
    };
    let cursor = env
        .call_method(
            &resolver,
            jni::jni_str!("query"),
            jni::jni_sig!(
                "(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;"
            ),
            &[
                JValue::Object(&uri),
                JValue::Object(&columns),
                JValue::Object(&selection),
                JValue::Object(&arguments),
                JValue::Object(&order),
            ],
        )?
        .l()?;
    if cursor.is_null() {
        return Err("the content provider did not answer".into());
    }
    let mut values = Vec::new();
    let read = loop {
        let moved = env
            .call_method(
                &cursor,
                jni::jni_str!("moveToNext"),
                jni::jni_sig!("()Z"),
                &[],
            )
            .and_then(|moved| moved.z());
        match moved {
            Ok(true) => {}
            Ok(false) => break Ok(()),
            Err(error) => break Err(java::JavaError::from(error)),
        }
        match java::in_frame(env, |env| row(env, &Row(&cursor))) {
            Ok(value) => values.push(value),
            Err(error) => break Err(error.into()),
        }
    };
    // A failed row already cleared its exception, so `close` can run.
    if !env.exception_check() {
        env.call_method(&cursor, jni::jni_str!("close"), jni::jni_sig!("()V"), &[])?;
    }
    read.map(|()| values)
}

/// The current row of a cursor; columns are numbered as they were asked for.
pub(crate) struct Row<'a>(&'a JObject<'a>);

impl Row<'_> {
    pub(crate) fn text(&self, env: &mut Env<'_>, column: i32) -> JavaResult<Option<String>> {
        let value = env
            .call_method(
                self.0,
                jni::jni_str!("getString"),
                jni::jni_sig!("(I)Ljava/lang/String;"),
                &[JValue::Int(column)],
            )?
            .l()?;
        Ok(opt_string(env, &value))
    }

    /// 0 for a null.
    pub(crate) fn number(&self, env: &mut Env<'_>, column: i32) -> JavaResult<i64> {
        Ok(env
            .call_method(
                self.0,
                jni::jni_str!("getLong"),
                jni::jni_sig!("(I)J"),
                &[JValue::Int(column)],
            )?
            .j()?)
    }
}
