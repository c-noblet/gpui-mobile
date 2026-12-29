//! A system picker or capture app, asked from a `GpuiRequestActivity`, for the
//! Packages that wait for its result.

use super::import::Uri;
use super::java::{self, JavaResult};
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
    /// What was picked.
    pub(crate) fn uris(&self) -> Result<Vec<Uri>, String> {
        let Some(data) = &self.data else {
            return Ok(Vec::new());
        };
        java::call(|env, _| super::import::picked_uris(env, data))
    }

    /// Copies of the documents in the cache, while their grant holds.
    pub(crate) fn import(&self, uris: &[Uri]) -> Result<Vec<std::path::PathBuf>, String> {
        java::call(|env, _| super::import::import_all(env, self.screen.activity(), uris))
    }
}

/// Starts the intent `make` builds and waits; `None` when the user cancels.
pub(crate) fn pick(
    make: impl for<'local> FnOnce(&mut Env<'local>) -> JavaResult<JObject<'local>> + Send + 'static,
) -> Result<Option<Picked>, String> {
    let answer = request::wait(request::ACTIVITY, move |env, screen| {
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
