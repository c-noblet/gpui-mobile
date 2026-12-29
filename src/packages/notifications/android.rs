// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `NotificationManager`. Nothing a notification says reaches a log.

use super::{Importance, Notification, NotificationChannel};
use crate::android::java::{self, JavaResult, system_service};
use jni::Env;
use jni::objects::{JObject, JValue};

fn manager<'local>(env: &mut Env<'local>, activity: &JObject<'_>) -> JavaResult<JObject<'local>> {
    system_service(env, activity, "notification")
}

fn create_channel(
    env: &mut Env<'_>,
    manager: &JObject<'_>,
    channel: &NotificationChannel,
) -> JavaResult<()> {
    let id = env.new_string(&channel.id)?;
    let name = env.new_string(&channel.name)?;
    // `IMPORTANCE_MIN` is 1 and `IMPORTANCE_MAX` 5, in the order of `Importance`.
    let java_channel = env.new_object(
        jni::jni_str!("android/app/NotificationChannel"),
        jni::jni_sig!("(Ljava/lang/String;Ljava/lang/CharSequence;I)V"),
        &[
            JValue::Object(&id),
            JValue::Object(&name),
            JValue::Int(channel.importance.as_i32().saturating_add(1)),
        ],
    )?;
    let description = env.new_string(&channel.description)?;
    env.call_method(
        &java_channel,
        jni::jni_str!("setDescription"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&description)],
    )?;
    env.call_method(
        manager,
        jni::jni_str!("createNotificationChannel"),
        jni::jni_sig!("(Landroid/app/NotificationChannel;)V"),
        &[JValue::Object(&java_channel)],
    )?;
    Ok(())
}

pub(super) fn initialize() -> Result<(), String> {
    java::call(|env, activity| {
        let manager = manager(env, activity)?;
        let channel = NotificationChannel {
            importance: Importance::Default,
            ..NotificationChannel::default()
        };
        create_channel(env, &manager, &channel)
    })
}

fn set_text(env: &mut Env<'_>, builder: &JObject<'_>, title: bool, text: &str) -> JavaResult<()> {
    let text = env.new_string(text)?;
    let method = if title {
        jni::jni_str!("setContentTitle")
    } else {
        jni::jni_str!("setContentText")
    };
    env.call_method(
        builder,
        method,
        jni::jni_sig!("(Ljava/lang/CharSequence;)Landroid/app/Notification$Builder;"),
        &[JValue::Object(&text)],
    )?;
    Ok(())
}

pub(super) fn show(notification: &Notification) -> Result<(), String> {
    java::call(|env, activity| {
        let manager = manager(env, activity)?;
        let enabled = env
            .call_method(
                &manager,
                jni::jni_str!("areNotificationsEnabled"),
                jni::jni_sig!("()Z"),
                &[],
            )?
            .z()?;
        if !enabled {
            return Err("notifications are off for this app: request Permission::Notification, or turn them on in the settings".into());
        }
        create_channel(env, &manager, &notification.channel)?;

        let channel = env.new_string(&notification.channel.id)?;
        let builder = env.new_object(
            jni::jni_str!("android/app/Notification$Builder"),
            jni::jni_sig!("(Landroid/content/Context;Ljava/lang/String;)V"),
            &[JValue::Object(activity), JValue::Object(&channel)],
        )?;
        let icon = env
            .get_static_field(
                jni::jni_str!("android/R$drawable"),
                jni::jni_str!("ic_dialog_info"),
                jni::jni_sig!("I"),
            )?
            .i()?;
        env.call_method(
            &builder,
            jni::jni_str!("setSmallIcon"),
            jni::jni_sig!("(I)Landroid/app/Notification$Builder;"),
            &[JValue::Int(icon)],
        )?;
        set_text(env, &builder, true, &notification.title)?;
        set_text(env, &builder, false, &notification.body)?;
        env.call_method(
            &builder,
            jni::jni_str!("setAutoCancel"),
            jni::jni_sig!("(Z)Landroid/app/Notification$Builder;"),
            &[JValue::Bool(true)],
        )?;
        let built = env
            .call_method(
                &builder,
                jni::jni_str!("build"),
                jni::jni_sig!("()Landroid/app/Notification;"),
                &[],
            )?
            .l()?;
        env.call_method(
            &manager,
            jni::jni_str!("notify"),
            jni::jni_sig!("(ILandroid/app/Notification;)V"),
            &[JValue::Int(notification.id), JValue::Object(&built)],
        )?;
        Ok(())
    })
}

pub(super) fn cancel(id: i32) -> Result<(), String> {
    java::call(|env, activity| {
        let manager = manager(env, activity)?;
        env.call_method(
            &manager,
            jni::jni_str!("cancel"),
            jni::jni_sig!("(I)V"),
            &[JValue::Int(id)],
        )?;
        Ok(())
    })
}

pub(super) fn cancel_all() -> Result<(), String> {
    java::call(|env, activity| {
        let manager = manager(env, activity)?;
        env.call_method(
            &manager,
            jni::jni_str!("cancelAll"),
            jni::jni_sig!("()V"),
            &[],
        )?;
        Ok(())
    })
}
