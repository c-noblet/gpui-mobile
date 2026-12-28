// Modified by the shared fork (c-noblet/gpui-mobile).

use std::sync::Mutex;

static INITIAL_LINK: Mutex<Option<String>> = Mutex::new(None);
static LATEST_LINK: Mutex<Option<String>> = Mutex::new(None);

#[expect(clippy::unwrap_used, unreachable_pub, reason = "baseline")]
pub fn get_initial_link() -> Result<Option<String>, String> {
    Ok(INITIAL_LINK.lock().unwrap().clone())
}

#[expect(clippy::unwrap_used, unreachable_pub, reason = "baseline")]
pub fn get_latest_link() -> Option<String> {
    LATEST_LINK.lock().unwrap().clone()
}

/// Called from the FFI layer when a URL is opened.
#[expect(clippy::unwrap_used, reason = "baseline")]
pub(crate) fn handle_open_url(url: String) {
    let is_initial = INITIAL_LINK.lock().unwrap().is_none();
    if is_initial {
        *INITIAL_LINK.lock().unwrap() = Some(url.clone());
    }
    *LATEST_LINK.lock().unwrap() = Some(url.clone());
    super::notify_deep_link(&url);
}
