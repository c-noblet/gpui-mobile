//! The native views laid over GPUI's content, all framework classes driven from Rust.
//!
//! Views belong to the UI thread: every change is posted to it, in order. They live
//! in one `FrameLayout` added to the Activity's window. They are only drawn in a window
//! whose surface was not taken, which a `NativeActivity` app asks for in its manifest:
//! see `GpuiInputActivity.drawBelowTheViews`.

use super::java::{self, JavaResult};
use super::jni as jni_helpers;
use crate::platform_view::{
    PlatformViewBounds, PlatformViewId, PlatformViewRegistry, clip_rects, pixel_rect,
};
use jni::Env;
use jni::objects::{JObject, JValue};
use jni::refs::Global;
use parking_lot::Mutex;
use std::collections::{BTreeMap, HashMap};

type Ref = Global<JObject<'static>>;

const OFF: &str = "native views are off: add <meta-data android:name=\"io.github.c_noblet.gpui_pocket.native_views\" android:value=\"true\" /> to the activity";

/// `View.VISIBLE`, `View.INVISIBLE` and `View.GONE`.
const VISIBLE: i32 = 0;
const INVISIBLE: i32 = 4;
const GONE: i32 = 8;
const MATCH_PARENT: i32 = -1;

struct NativeView {
    container: Ref,
    content: Ref,
    web: bool,
    visible: bool,
}

#[derive(Default)]
struct Views {
    /// The Activity the views are in, and the layout that holds them.
    root: Option<(Ref, Ref)>,
    views: BTreeMap<u64, NativeView>,
}

static VIEWS: Mutex<Views> = Mutex::new(Views {
    root: None,
    views: BTreeMap::new(),
});

/// Runs `change` on the UI thread: now if this is it, else posted to it.
fn on_ui(
    change: impl FnOnce(&mut Env<'_>, &JObject<'_>) -> JavaResult<()> + Send + 'static,
) -> Result<(), String> {
    let run = move || {
        if let Err(error) = java::call(change) {
            log::error!("native view: {error}");
        }
    };
    // SAFETY: both calls only read the ids of this process and thread.
    if unsafe { libc::gettid() == libc::getpid() } {
        run();
    } else {
        let app = jni_helpers::android_app().ok_or("no Activity to show native views in")?;
        app.run_on_java_main_thread(Box::new(run));
    }
    Ok(())
}

/// Runs `change` on a view that still exists.
fn with_view(
    id: PlatformViewId,
    change: impl FnOnce(&mut Env<'_>, &mut NativeView) -> JavaResult<()> + Send + 'static,
) -> Result<(), String> {
    on_ui(move |env, _| match VIEWS.lock().views.get_mut(&id.0) {
        Some(view) => change(env, view),
        None => Ok(()),
    })
}

/// Drops the views of earlier Activities: they went with their windows.
pub(crate) fn forget_all() {
    let mut views = VIEWS.lock();
    views.root = None;
    views.views.clear();
    PlatformViewRegistry::global().forget_views();
}

fn layout_params<'local>(
    env: &mut Env<'local>,
    [left, top, width, height]: [i32; 4],
) -> JavaResult<JObject<'local>> {
    let params = env.new_object(
        jni::jni_str!("android/widget/FrameLayout$LayoutParams"),
        jni::jni_sig!("(II)V"),
        &[JValue::Int(width), JValue::Int(height)],
    )?;
    env.set_field(
        &params,
        jni::jni_str!("leftMargin"),
        jni::jni_sig!("I"),
        JValue::Int(left),
    )?;
    env.set_field(
        &params,
        jni::jni_str!("topMargin"),
        jni::jni_sig!("I"),
        JValue::Int(top),
    )?;
    Ok(params)
}

fn frame_layout<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
) -> JavaResult<JObject<'local>> {
    Ok(env.new_object(
        jni::jni_str!("android/widget/FrameLayout"),
        jni::jni_sig!("(Landroid/content/Context;)V"),
        &[JValue::Object(activity)],
    )?)
}

fn add_view(
    env: &mut Env<'_>,
    parent: &JObject<'_>,
    child: &JObject<'_>,
    params: &JObject<'_>,
) -> JavaResult<()> {
    env.call_method(
        parent,
        jni::jni_str!("addView"),
        jni::jni_sig!("(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V"),
        &[JValue::Object(child), JValue::Object(params)],
    )?;
    Ok(())
}

/// The layout for the views of `activity`, added to its window the first time.
fn root(env: &mut Env<'_>, activity: &JObject<'_>, views: &mut Views) -> JavaResult<()> {
    if let Some((owner, _)) = &views.root {
        if env.is_same_object(owner, activity)? {
            return Ok(());
        }
    }
    views.views.clear();
    let layout = frame_layout(env, activity)?;
    let params = layout_params(env, [0, 0, MATCH_PARENT, MATCH_PARENT])?;
    // The decor view is the window: GPUI's coordinates are relative to it.
    let window = env
        .call_method(
            activity,
            jni::jni_str!("getWindow"),
            jni::jni_sig!("()Landroid/view/Window;"),
            &[],
        )?
        .l()?;
    let decor = env
        .call_method(
            &window,
            jni::jni_str!("getDecorView"),
            jni::jni_sig!("()Landroid/view/View;"),
            &[],
        )?
        .l()?;
    env.call_method(
        &decor,
        jni::jni_str!("addView"),
        jni::jni_sig!("(Landroid/view/View;Landroid/view/ViewGroup$LayoutParams;)V"),
        &[JValue::Object(&layout), JValue::Object(&params)],
    )?;
    views.root = Some((env.new_global_ref(activity)?, env.new_global_ref(&layout)?));
    Ok(())
}

fn set_bool(
    env: &mut Env<'_>,
    target: &JObject<'_>,
    method: &jni::strings::JNIStr,
    value: bool,
) -> JavaResult<()> {
    env.call_method(
        target,
        method,
        jni::jni_sig!("(Z)V"),
        &[JValue::Bool(value)],
    )?;
    Ok(())
}

/// The framework's own clients: without one a link opens in the browser.
fn set_clients(env: &mut Env<'_>, view: &JObject<'_>) -> JavaResult<()> {
    let client = env.new_object(
        jni::jni_str!("android/webkit/WebViewClient"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    env.call_method(
        view,
        jni::jni_str!("setWebViewClient"),
        jni::jni_sig!("(Landroid/webkit/WebViewClient;)V"),
        &[JValue::Object(&client)],
    )?;
    let chrome = env.new_object(
        jni::jni_str!("android/webkit/WebChromeClient"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    env.call_method(
        view,
        jni::jni_str!("setWebChromeClient"),
        jni::jni_sig!("(Landroid/webkit/WebChromeClient;)V"),
        &[JValue::Object(&chrome)],
    )?;
    Ok(())
}

fn web_view<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
    params: &HashMap<String, String>,
) -> JavaResult<JObject<'local>> {
    let flag = |key: &str| params.get(key).is_none_or(|value| value == "true");
    let view = env.new_object(
        jni::jni_str!("android/webkit/WebView"),
        jni::jni_sig!("(Landroid/content/Context;)V"),
        &[JValue::Object(activity)],
    )?;
    let settings = env
        .call_method(
            &view,
            jni::jni_str!("getSettings"),
            jni::jni_sig!("()Landroid/webkit/WebSettings;"),
            &[],
        )?
        .l()?;
    let zoom = flag("zoom_enabled");
    for (method, value) in [
        (
            jni::jni_str!("setJavaScriptEnabled"),
            flag("javascript_enabled"),
        ),
        (
            jni::jni_str!("setDomStorageEnabled"),
            flag("dom_storage_enabled"),
        ),
        (jni::jni_str!("setBuiltInZoomControls"), zoom),
        (jni::jni_str!("setDisplayZoomControls"), false),
        (jni::jni_str!("setLoadWithOverviewMode"), true),
        (jni::jni_str!("setUseWideViewPort"), true),
    ] {
        set_bool(env, &settings, method, value)?;
    }
    if let Some(agent) = params.get("user_agent") {
        let agent = env.new_string(agent)?;
        env.call_method(
            &settings,
            jni::jni_str!("setUserAgentString"),
            jni::jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&agent)],
        )?;
    }
    set_clients(env, &view)?;
    load(env, &view, params)?;
    Ok(view)
}

fn load(env: &mut Env<'_>, view: &JObject<'_>, params: &HashMap<String, String>) -> JavaResult<()> {
    if let Some(html) = params.get("html") {
        let html = env.new_string(html)?;
        let mime = env.new_string("text/html")?;
        let encoding = env.new_string("UTF-8")?;
        let none = JObject::null();
        env.call_method(
            view,
            jni::jni_str!("loadDataWithBaseURL"),
            jni::jni_sig!(
                "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)V"
            ),
            &[
                JValue::Object(&none),
                JValue::Object(&html),
                JValue::Object(&mime),
                JValue::Object(&encoding),
                JValue::Object(&none),
            ],
        )?;
    } else if let Some(url) = params.get("url") {
        let url = env.new_string(url)?;
        env.call_method(
            view,
            jni::jni_str!("loadUrl"),
            jni::jni_sig!("(Ljava/lang/String;)V"),
            &[JValue::Object(&url)],
        )?;
    }
    Ok(())
}

/// The view of a media Package, from the static method of its class.
fn content<'local>(
    env: &mut Env<'local>,
    activity: &JObject<'_>,
    view_type: &str,
    params: &HashMap<String, String>,
) -> JavaResult<JObject<'local>> {
    match view_type {
        "webview" => web_view(env, activity, params),
        #[cfg(feature = "video_player")]
        "video_player" => {
            let id = params.get("player_id").and_then(|id| id.parse().ok());
            crate::packages::video_player::surface_view(env, activity, id.ok_or("no player id")?)
        }
        #[cfg(feature = "camera")]
        "camera_preview" => {
            let id = params.get("session_id").and_then(|id| id.parse().ok());
            crate::packages::camera::preview_view(env, activity, id.ok_or("no camera id")?)
        }
        // A map is a placeholder: the real one needs the Maps SDK.
        "map" => {
            let view = frame_layout(env, activity)?;
            env.call_method(
                &view,
                jni::jni_str!("setBackgroundColor"),
                jni::jni_sig!("(I)V"),
                &[JValue::Int(i32::from_ne_bytes(
                    0xFFE0_E0E0_u32.to_ne_bytes(),
                ))],
            )?;
            Ok(view)
        }
        _ => frame_layout(env, activity),
    }
}

fn density(env: &mut Env<'_>, activity: &JObject<'_>) -> JavaResult<f32> {
    let resources = env
        .call_method(
            activity,
            jni::jni_str!("getResources"),
            jni::jni_sig!("()Landroid/content/res/Resources;"),
            &[],
        )?
        .l()?;
    let metrics = env
        .call_method(
            &resources,
            jni::jni_str!("getDisplayMetrics"),
            jni::jni_sig!("()Landroid/util/DisplayMetrics;"),
            &[],
        )?
        .l()?;
    Ok(env
        .get_field(&metrics, jni::jni_str!("density"), jni::jni_sig!("F"))?
        .f()?)
}

/// Fails when the window could not draw a native view: a `NativeActivity` that did not
/// ask for them. An Activity of another kind keeps its own window.
pub(crate) fn check_enabled() -> Result<(), String> {
    let enabled = java::call(|env, activity| {
        if !env.is_instance_of(activity, jni::jni_str!("android/app/NativeActivity"))? {
            return Ok(true);
        }
        Ok(env
            .call_method(
                activity,
                jni::jni_str!("gpuiNativeViews"),
                jni::jni_sig!("()Z"),
                &[],
            )?
            .z()?)
    });
    match enabled {
        Ok(true) => Ok(()),
        Ok(false) => Err(OFF.into()),
        Err(error) => Err(format!("{OFF} ({error})")),
    }
}

pub(crate) fn create(
    id: PlatformViewId,
    view_type: String,
    bounds: PlatformViewBounds,
    params: HashMap<String, String>,
) -> Result<(), String> {
    check_enabled()?;
    on_ui(move |env, activity| {
        let mut views = VIEWS.lock();
        root(env, activity, &mut views)?;
        let container = frame_layout(env, activity)?;
        let content = content(env, activity, &view_type, &params)?;
        let fill = layout_params(env, [0, 0, MATCH_PARENT, MATCH_PARENT])?;
        add_view(env, &container, &content, &fill)?;
        let density = density(env, activity)?;
        let place = layout_params(env, pixel_rect(bounds, density))?;
        if let Some((_, root)) = &views.root {
            add_view(env, root, &container, &place)?;
        }
        let view = NativeView {
            container: env.new_global_ref(&container)?,
            content: env.new_global_ref(&content)?,
            web: view_type == "webview",
            visible: true,
        };
        views.views.insert(id.0, view);
        Ok(())
    })
}

/// Sizes the container to the part of the view that shows, and shifts the view in it
/// by what is cut: a `FrameLayout` does not draw its children outside of itself.
pub(crate) fn set_bounds(
    id: PlatformViewId,
    bounds: PlatformViewBounds,
    visible: Option<PlatformViewBounds>,
) -> Result<(), String> {
    on_ui(move |env, activity| {
        let density = density(env, activity)?;
        let views = VIEWS.lock();
        let Some(view) = views.views.get(&id.0) else {
            return Ok(());
        };
        let (outer, inner) = clip_rects(bounds, visible, density);
        for (target, rect) in [(&view.container, outer), (&view.content, inner)] {
            let params = layout_params(env, rect)?;
            env.call_method(
                target,
                jni::jni_str!("setLayoutParams"),
                jni::jni_sig!("(Landroid/view/ViewGroup$LayoutParams;)V"),
                &[JValue::Object(&params)],
            )?;
        }
        Ok(())
    })
}

fn set_visibility(env: &mut Env<'_>, view: &NativeView, visibility: i32) -> JavaResult<()> {
    env.call_method(
        &view.container,
        jni::jni_str!("setVisibility"),
        jni::jni_sig!("(I)V"),
        &[JValue::Int(visibility)],
    )?;
    Ok(())
}

pub(crate) fn set_visible(id: PlatformViewId, visible: bool) -> Result<(), String> {
    with_view(id, move |env, view| {
        view.visible = visible;
        set_visibility(env, view, if visible { VISIBLE } else { GONE })
    })
}

pub(crate) fn set_z_index(id: PlatformViewId, z_index: i32) -> Result<(), String> {
    with_view(id, move |env, view| {
        #[expect(clippy::cast_precision_loss, reason = "small orders")]
        let z = z_index as f32;
        env.call_method(
            &view.container,
            jni::jni_str!("setZ"),
            jni::jni_sig!("(F)V"),
            &[JValue::Float(z)],
        )?;
        Ok(())
    })
}

fn remove(env: &mut Env<'_>, root: &JObject<'_>, view: &NativeView) -> JavaResult<()> {
    env.call_method(
        root,
        jni::jni_str!("removeView"),
        jni::jni_sig!("(Landroid/view/View;)V"),
        &[JValue::Object(&view.container)],
    )?;
    env.call_method(
        &view.container,
        jni::jni_str!("removeAllViews"),
        jni::jni_sig!("()V"),
        &[],
    )?;
    if view.web {
        env.call_method(
            &view.content,
            jni::jni_str!("destroy"),
            jni::jni_sig!("()V"),
            &[],
        )?;
    }
    Ok(())
}

pub(crate) fn dispose(id: PlatformViewId) -> Result<(), String> {
    on_ui(move |env, _| {
        let mut views = VIEWS.lock();
        match (views.views.remove(&id.0), &views.root) {
            (Some(view), Some((_, root))) => remove(env, root, &view),
            _ => Ok(()),
        }
    })
}

pub(crate) fn dispose_all() {
    let disposed = on_ui(|env, _| {
        let mut views = VIEWS.lock();
        let all = std::mem::take(&mut views.views);
        PlatformViewRegistry::global().forget_views();
        if let Some((_, root)) = &views.root {
            for view in all.values() {
                java::in_frame(env, |env| remove(env, root, view))?;
            }
        }
        Ok(())
    });
    if let Err(error) = disposed {
        log::warn!("native views: {error}");
    }
}

/// Hides every view while the app is in the background, or gives each back the
/// visibility it had.
fn show_all(foreground: bool) {
    let changed = on_ui(move |env, _| {
        for view in VIEWS.lock().views.values() {
            let visibility = match (foreground, view.visible) {
                (true, true) => VISIBLE,
                (true, false) => GONE,
                (false, _) => INVISIBLE,
            };
            set_visibility(env, view, visibility)?;
        }
        Ok(())
    });
    if let Err(error) = changed {
        log::warn!("native views: {error}");
    }
}

pub(crate) fn pause() {
    show_all(false);
}

pub(crate) fn resume() {
    show_all(true);
}

/// Runs `script` in a web view.
pub(crate) fn evaluate_javascript(id: PlatformViewId, script: String) -> Result<(), String> {
    with_view(id, move |env, view| {
        let script = env.new_string(&script)?;
        let none = JObject::null();
        env.call_method(
            &view.content,
            jni::jni_str!("evaluateJavascript"),
            jni::jni_sig!("(Ljava/lang/String;Landroid/webkit/ValueCallback;)V"),
            &[JValue::Object(&script), JValue::Object(&none)],
        )?;
        Ok(())
    })
}

/// Calls a method of a web view that takes and returns nothing.
pub(crate) fn web_call(
    id: PlatformViewId,
    method: &'static jni::strings::JNIStr,
) -> Result<(), String> {
    with_view(id, move |env, view| {
        env.call_method(&view.content, method, jni::jni_sig!("()V"), &[])?;
        Ok(())
    })
}
