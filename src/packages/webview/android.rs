// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! Calls on the `WebView` behind a handle.

use super::WebViewHandle;
use crate::android::views;
use crate::platform_view::{PlatformViewId, PlatformViewRegistry};

/// The view of a handle that is still on screen.
fn view(handle: &WebViewHandle) -> Result<PlatformViewId, String> {
    handle
        .platform_handle
        .as_ref()
        .map(|view| view.id())
        .filter(|id| PlatformViewRegistry::global().contains(*id))
        .ok_or_else(|| "No active WebView".into())
}

pub(super) fn evaluate_javascript(handle: &WebViewHandle, script: &str) -> Result<(), String> {
    views::evaluate_javascript(view(handle)?, script.into())
}

pub(super) fn go_back(handle: &WebViewHandle) -> Result<(), String> {
    // Does nothing when there is no page to go back to.
    views::web_call(view(handle)?, jni::jni_str!("goBack"))
}

pub(super) fn reload(handle: &WebViewHandle) -> Result<(), String> {
    views::web_call(view(handle)?, jni::jni_str!("reload"))
}

pub(super) fn stop_loading(handle: &WebViewHandle) -> Result<(), String> {
    views::web_call(view(handle)?, jni::jni_str!("stopLoading"))
}
