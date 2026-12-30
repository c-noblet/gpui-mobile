// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Android Storage Access Framework bridge returning readable local files.
//!
//! The prompt is a request of `GpuiRequestActivity` (see `request.rs`). Nothing waits
//! on GPUI's event thread: that would deadlock Android's pause/resume handshakes.

use super::import::{import_all, picked_uris};
use super::java::{self, JavaResult};
use super::request::{self, Answer, Screen};
use anyhow::{Result, anyhow};
use futures::channel::oneshot;
use gpui::PathPromptOptions;
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use std::path::PathBuf;

/// `Intent.FLAG_GRANT_READ_URI_PERMISSION`.
const GRANT_READ: i32 = 1;

type Picked = Result<Option<Vec<PathBuf>>>;

pub(super) fn prompt(options: PathPromptOptions) -> oneshot::Receiver<Picked> {
    let (sender, receiver) = oneshot::channel();
    if !options.files || options.directories {
        let _ = sender.send(Err(anyhow!(
            "Android file prompts support files only; directory URIs are not filesystem paths"
        )));
        return receiver;
    }
    let sender = std::sync::Arc::new(parking_lot::Mutex::new(Some(sender)));
    let answer = sender.clone();
    let multiple = options.multiple;
    let opened = request::open(
        request::ACTIVITY,
        move |env, screen| launch(env, screen, multiple),
        move |env, answered| picked(env, answered, &answer),
    );
    if let Err(error) = opened {
        complete(&sender, Err(anyhow!(error)));
    }
    receiver
}

type Sender = std::sync::Arc<parking_lot::Mutex<Option<oneshot::Sender<Picked>>>>;

fn complete(sender: &Sender, picked: Picked) {
    if let Some(sender) = sender.lock().take() {
        let _ = sender.send(picked);
    }
}

/// Opens the system's document picker from the request Activity.
fn launch(env: &mut Env<'_>, screen: &JObject<'_>, multiple: bool) -> JavaResult<()> {
    let action = env.new_string("android.intent.action.OPEN_DOCUMENT")?;
    let intent = env.new_object(
        jni::jni_str!("android/content/Intent"),
        jni::jni_sig!("(Ljava/lang/String;)V"),
        &[JValue::Object(&action)],
    )?;
    let category = env.new_string("android.intent.category.OPENABLE")?;
    env.call_method(
        &intent,
        jni::jni_str!("addCategory"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&category)],
    )?;
    let any = env.new_string("*/*")?;
    env.call_method(
        &intent,
        jni::jni_str!("setType"),
        jni::jni_sig!("(Ljava/lang/String;)Landroid/content/Intent;"),
        &[JValue::Object(&any)],
    )?;
    let extra = env.new_string("android.intent.extra.ALLOW_MULTIPLE")?;
    env.call_method(
        &intent,
        jni::jni_str!("putExtra"),
        jni::jni_sig!("(Ljava/lang/String;Z)Landroid/content/Intent;"),
        &[JValue::Object(&extra), JValue::Bool(multiple)],
    )?;
    env.call_method(
        &intent,
        jni::jni_str!("addFlags"),
        jni::jni_sig!("(I)Landroid/content/Intent;"),
        &[JValue::Int(GRANT_READ)],
    )?;
    env.call_method(
        screen,
        jni::jni_str!("startActivityForResult"),
        jni::jni_sig!("(Landroid/content/Intent;I)V"),
        &[JValue::Object(&intent), JValue::Int(request::REQUEST_CODE)],
    )?;
    Ok(())
}

fn picked(env: &mut Env<'_>, answer: Answer, sender: &Sender) {
    match answer {
        Answer::Result {
            ok: true,
            data: Some(data),
            screen,
        } => match java::in_frame(env, |env| picked_uris(env, &data)) {
            Ok(uris) => import_then_finish(screen, uris, sender.clone()),
            Err(error) => complete(sender, Err(anyhow!(error))),
        },
        Answer::Result { .. }
        | Answer::Permissions { .. }
        | Answer::Prompt { .. }
        | Answer::Cancelled => {
            complete(sender, Ok(None));
        }
        Answer::Failed(error) => complete(sender, Err(anyhow!(error))),
    }
}

/// Reads the documents away from the UI thread, since a remote provider's file can
/// be large. The request Activity stays meanwhile, and its temporary URI grants with it.
fn import_then_finish(screen: Screen, uris: Vec<Global<JObject<'static>>>, sender: Sender) {
    let failed = sender.clone();
    let spawned = std::thread::Builder::new()
        .name("gpui-file-import".into())
        .spawn(move || {
            // `prompt_for_paths` has no size limit.
            let picked = super::jni::with_env(|env| {
                import_all(env, screen.activity(), &uris, None).map_err(|error| error.to_string())
            });
            complete(
                &sender,
                picked
                    .map(|paths| (!paths.is_empty()).then_some(paths))
                    .map_err(|error| anyhow!(error)),
            );
            drop(screen);
        });
    if let Err(error) = spawned {
        complete(&failed, Err(error.into()));
    }
}
