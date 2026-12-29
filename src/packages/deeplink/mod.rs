// Modified by the shared fork (c-noblet/gpui-mobile).

//! Deep linking — handle incoming URLs and universal links.

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
pub(crate) mod ios;

use std::sync::Mutex;

/// Callback type for deep link events.
type DeepLinkCallback = Box<dyn Fn(&str) + Send + 'static>;

static CALLBACK: Mutex<Option<DeepLinkCallback>> = Mutex::new(None);

/// Register a callback to be invoked when a deep link is received.
#[expect(clippy::unwrap_used, reason = "baseline")]
pub fn set_deep_link_handler(handler: impl Fn(&str) + Send + 'static) {
    *CALLBACK.lock().unwrap() = Some(Box::new(handler));
}

/// Called internally when a deep link URL is received.
#[allow(dead_code, reason = "baseline")]
#[expect(clippy::unwrap_used, reason = "baseline")]
pub(crate) fn notify_deep_link(url: &str) {
    #[cfg(target_os = "android")]
    android::received(url);
    if let Some(cb) = CALLBACK.lock().unwrap().as_ref() {
        cb(url);
    }
}

/// Get the initial deep link URL that launched the app (if any).
pub fn get_initial_link() -> Result<Option<String>, String> {
    #[cfg(target_os = "ios")]
    {
        ios::get_initial_link()
    }
    #[cfg(target_os = "android")]
    {
        android::get_initial_link()
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        Ok(None)
    }
}

/// Get the latest deep link URL received while the app was running.
pub fn get_latest_link() -> Option<String> {
    #[cfg(target_os = "ios")]
    {
        ios::get_latest_link()
    }
    #[cfg(target_os = "android")]
    {
        android::get_latest_link()
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        None
    }
}
