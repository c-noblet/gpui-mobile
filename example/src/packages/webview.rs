use std::sync::Arc;

use gpui_pocket::packages::webview::{self, WebViewHandle, WebViewSettings};
use gpui_pocket::platform_view::PlatformViewHandle;

use super::state::Held;
use crate::calls::{Call, Outcome, Spec, show};

const PAGE: &str = "<h1>Local page</h1><p id='p'>Waiting for a script.</p>\
    <p><a href='https://example.com'>A link</a></p><input aria-label='Web field'>";
const SCRIPT: &str = "document.getElementById('p').textContent = 'The script ran.'";

static VIEW: Held<WebViewHandle> = Held::new();

pub(crate) const SPEC: Spec = Spec {
    preview: Some(preview),
    leave: Some(|| {
        // The screen is gone, nothing can show an error.
        let _ = dismiss();
    }),
    ..Spec::new(
        "webview",
        "Web view",
        &[
            Call {
                label: "Load local page",
                run: || keep(webview::load_html(PAGE, &WebViewSettings::default())?),
            },
            Call {
                label: "Load web page",
                run: || {
                    let url = "https://example.com";
                    keep(webview::load_url(url, &WebViewSettings::default())?)
                },
            },
            Call {
                label: "Run script",
                run: || VIEW.with(|view| show(webview::evaluate_javascript(view, SCRIPT))),
            },
            Call {
                label: "Go back",
                run: || VIEW.with(|view| show(webview::go_back(view))),
            },
            Call {
                label: "Reload",
                run: || VIEW.with(|view| show(webview::reload(view))),
            },
            Call {
                label: "Stop loading",
                run: || VIEW.with(|view| show(webview::stop_loading(view))),
            },
            Call {
                label: "Dismiss",
                run: dismiss,
            },
        ],
    )
};

fn preview() -> Option<Arc<PlatformViewHandle>> {
    VIEW.lock()
        .as_ref()
        .and_then(WebViewHandle::platform_view_handle)
}

fn keep(view: WebViewHandle) -> Outcome {
    // Replacing the old one dismisses it first, so that only one is on screen.
    let _ = dismiss();
    *VIEW.lock() = Some(view);
    Ok("loaded".into())
}

fn dismiss() -> Outcome {
    let view = VIEW.lock().take().ok_or("create it first")?;
    show(webview::dismiss(view))
}
