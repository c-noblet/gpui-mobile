//! A native view placed by GPUI's layout, with no Package.

use std::sync::{Arc, Mutex, PoisonError};

use gpui_pocket::platform_view::{PlatformViewHandle, PlatformViewParams, PlatformViewRegistry};

use crate::calls::{Call, Outcome, Spec};

/// Pocket's Java draws this type as a plain light grey `FrameLayout`.
const GREY_VIEW: &str = "map";

static VIEW: Mutex<Option<Arc<PlatformViewHandle>>> = Mutex::new(None);

pub(super) const SPEC: Spec = Spec {
    preview: Some(preview),
    leave: Some(remove),
    ..Spec::new(
        "native-view",
        "Native view",
        &[
            Call {
                label: "Create view",
                run: create,
            },
            Call {
                label: "Remove view",
                run: || {
                    remove();
                    Ok("removed".into())
                },
            },
        ],
    )
};

fn slot() -> std::sync::MutexGuard<'static, Option<Arc<PlatformViewHandle>>> {
    VIEW.lock().unwrap_or_else(PoisonError::into_inner)
}

fn preview() -> Option<Arc<PlatformViewHandle>> {
    slot().clone()
}

fn remove() {
    if let Some(handle) = slot().take() {
        handle.dispose();
    }
}

#[cfg(target_os = "android")]
fn register() {
    use gpui_pocket::android::platform_view::AndroidPlatformViewFactory;

    let factory = AndroidPlatformViewFactory::new(GREY_VIEW);
    PlatformViewRegistry::global().register(GREY_VIEW, Box::new(factory));
}

#[cfg(not(target_os = "android"))]
fn register() {}

fn create() -> Outcome {
    register();
    remove();
    let registry = PlatformViewRegistry::global();
    let handle = registry.create_view(GREY_VIEW, PlatformViewParams::default())?;
    let id = handle.id();
    *slot() = Some(Arc::new(handle));
    Ok(format!("{id}"))
}
