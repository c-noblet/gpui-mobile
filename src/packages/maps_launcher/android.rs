// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! `geo:` and `google.navigation:` intents. Whatever map app the user has answers.

use crate::android::java::{self, JavaResult, set_package, start_activity, view_intent};
use jni::Env;
use jni::objects::{JObject, JValue};

const GOOGLE_MAPS: &str = "com.google.android.apps.maps";

fn open(env: &mut Env<'_>, activity: &JObject<'_>, uri: &str) -> JavaResult<bool> {
    let intent = view_intent(env, uri)?;
    Ok(start_activity(env, activity, &intent))
}

pub(super) fn open_coordinates(
    latitude: f64,
    longitude: f64,
    label: Option<&str>,
) -> Result<bool, String> {
    let label = label.map_or_else(String::new, |label| format!("({})", percent_encode(label)));
    let uri = format!("geo:{latitude},{longitude}?q={latitude},{longitude}{label}");
    java::call(|env, activity| open(env, activity, &uri))
}

pub(super) fn open_query(query: &str) -> Result<bool, String> {
    let uri = format!("geo:0,0?q={}", percent_encode(query));
    java::call(|env, activity| open(env, activity, &uri))
}

/// Google Maps' navigation when it is installed, else a point any map app shows.
pub(super) fn open_directions(
    latitude: f64,
    longitude: f64,
    label: Option<&str>,
) -> Result<bool, String> {
    let label = label.map_or_else(String::new, |label| format!("{}@", percent_encode(label)));
    java::call(|env, activity| {
        let navigation = format!("google.navigation:q={label}{latitude},{longitude}");
        let intent = view_intent(env, &navigation)?;
        set_package(env, &intent, GOOGLE_MAPS)?;
        if start_activity(env, activity, &intent) {
            return Ok(true);
        }
        let point = format!("geo:{latitude},{longitude}?q={latitude},{longitude}");
        open(env, activity, &point)
    })
}

pub(super) fn is_available() -> Result<bool, String> {
    java::call(|env, activity| {
        let intent = view_intent(env, "geo:0,0")?;
        let manager = java::package_manager(env, activity)?;
        let resolved = env
            .call_method(
                &manager,
                jni::jni_str!("resolveActivity"),
                jni::jni_sig!("(Landroid/content/Intent;I)Landroid/content/pm/ResolveInfo;"),
                &[JValue::Object(&intent), JValue::Int(0)],
            )?
            .l()?;
        Ok(!resolved.is_null())
    })
}

/// Percent-encoding of a URI component.
fn percent_encode(input: &str) -> String {
    input
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(byte).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
