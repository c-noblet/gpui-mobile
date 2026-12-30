//! A system picker or capture app, asked from a `GpuiRequestActivity`, for the
//! Packages that wait for its result.

use super::import::Uri;
use super::java::{self, JavaResult};
use super::jni as jni_helpers;
use super::picker::ImportError;
use super::request::{self, Answer, Screen};
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;

/// The result of a pick. The URI grants of `data` last as long as this value.
pub(crate) struct Picked {
    pub(crate) data: Option<Global<JObject<'static>>>,
    screen: Screen,
}

impl Picked {
    /// The Activity that holds the grants.
    #[allow(dead_code, reason = "only file_selector calls it")]
    pub(crate) fn activity(&self) -> &JObject<'static> {
        self.screen.activity()
    }

    /// What was picked.
    pub(crate) fn uris(&self) -> Result<Vec<Uri>, String> {
        let Some(data) = &self.data else {
            return Ok(Vec::new());
        };
        java::call(|env, _| super::import::picked_uris(env, data))
    }

    /// Copies of the documents in the cache, while their grant holds.
    pub(crate) fn import(
        &self,
        uris: &[Uri],
        max_bytes: Option<u64>,
    ) -> Result<Vec<std::path::PathBuf>, ImportError> {
        jni_helpers::with_env(|env| {
            Ok(super::import::import_all(
                env,
                self.screen.activity(),
                uris,
                max_bytes,
            ))
        })?
    }
}

/// Starts the intent `make` builds and waits; `None` when the user cancels.
pub(crate) fn pick(
    make: impl for<'local> FnOnce(&mut Env<'local>) -> JavaResult<JObject<'local>> + Send + 'static,
) -> Result<Option<Picked>, String> {
    ask(None, make)
}

/// [`pick`] for a save, whose `token` the request Activity keeps across process death.
#[allow(dead_code, reason = "only file_selector calls it")]
pub(crate) fn pick_tagged(
    token: &str,
    make: impl for<'local> FnOnce(&mut Env<'local>) -> JavaResult<JObject<'local>> + Send + 'static,
) -> Result<Option<Picked>, String> {
    ask(Some(token), make)
}

fn ask(
    token: Option<&str>,
    make: impl for<'local> FnOnce(&mut Env<'local>) -> JavaResult<JObject<'local>> + Send + 'static,
) -> Result<Option<Picked>, String> {
    let answer = request::wait_tagged(request::ACTIVITY, token, move |env, screen| {
        let intent = make(env)?;
        env.call_method(
            screen,
            jni::jni_str!("startActivityForResult"),
            jni::jni_sig!("(Landroid/content/Intent;I)V"),
            &[JValue::Object(&intent), JValue::Int(request::REQUEST_CODE)],
        )?;
        Ok(())
    })?;
    Ok(match answer {
        Answer::Result {
            ok: true,
            data,
            screen,
        } => Some(Picked { data, screen }),
        Answer::Result { .. }
        | Answer::Permissions { .. }
        | Answer::Prompt { .. }
        | Answer::Cancelled
        | Answer::Failed(_) => None,
    })
}
