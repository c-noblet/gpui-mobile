// Modified by the shared fork (c-noblet/gpui-mobile).

//! Android platform view implementation.
//!
//! Embeds native Android `View` instances in the GPUI render tree using
//! hybrid composition: they are added to the Activity's window and positioned to
//! match GPUI element bounds (`views.rs`).

use super::views;
use crate::platform_view::{
    PlatformView, PlatformViewBounds, PlatformViewFactory, PlatformViewId, PlatformViewParams,
};
use std::sync::atomic::{AtomicBool, Ordering};

/// Android implementation of a platform view.
///
/// In hybrid composition mode, this creates a native Android `View` and
/// adds it to the Activity's window. The view is positioned absolutely
/// to match the GPUI element's screen coordinates.
pub struct AndroidPlatformView {
    id: PlatformViewId,
    view_type: String,
    disposed: AtomicBool,
    /// Where the view was last placed, and the part to show: a paint repeats them
    /// on every frame.
    placed: parking_lot::Mutex<(PlatformViewBounds, Option<PlatformViewBounds>)>,
}

impl AndroidPlatformView {
    /// Create a new Android platform view. The view itself appears on the UI
    /// thread's next turn; a failure there is logged.
    pub fn new(view_type: &str, params: &PlatformViewParams) -> Result<Self, String> {
        let id = PlatformViewId::next();
        views::create(
            id,
            view_type.to_string(),
            params.bounds,
            params.creation_params.clone(),
        )?;
        Ok(Self {
            id,
            view_type: view_type.to_string(),
            disposed: AtomicBool::new(false),
            placed: parking_lot::Mutex::new((params.bounds, None)),
        })
    }

    fn place(&self, bounds: PlatformViewBounds, visible: Option<PlatformViewBounds>) {
        let previous = std::mem::replace(&mut *self.placed.lock(), (bounds, visible));
        if previous != (bounds, visible) {
            self.apply(|| views::set_bounds(self.id, bounds, visible));
        }
    }

    fn apply(&self, change: impl FnOnce() -> Result<(), String>) {
        if self.disposed.load(Ordering::Relaxed) {
            return;
        }
        if let Err(error) = change() {
            log::warn!("{}: {error}", self.id);
        }
    }
}

impl PlatformView for AndroidPlatformView {
    fn id(&self) -> PlatformViewId {
        self.id
    }

    fn view_type(&self) -> &str {
        &self.view_type
    }

    fn set_bounds(&self, bounds: PlatformViewBounds) {
        self.place(bounds, None);
    }

    fn set_frame(&self, bounds: PlatformViewBounds, visible: PlatformViewBounds) {
        self.place(bounds, Some(visible));
    }

    fn set_visible(&self, visible: bool) {
        self.apply(|| views::set_visible(self.id, visible));
    }

    fn set_z_index(&self, z_index: i32) {
        self.apply(|| views::set_z_index(self.id, z_index));
    }

    fn dispose(&self) {
        if self.disposed.swap(true, Ordering::Relaxed) {
            return; // Already disposed
        }
        if let Err(error) = views::dispose(self.id) {
            log::warn!("{}: {error}", self.id);
        }
    }

    fn is_disposed(&self) -> bool {
        self.disposed.load(Ordering::Relaxed)
    }
}

/// Generic Android platform view factory.
///
/// The type string picks the `View` to instantiate.
pub struct AndroidPlatformViewFactory {
    view_type: String,
}

impl AndroidPlatformViewFactory {
    #[expect(missing_docs, reason = "baseline")]
    pub fn new(view_type: &str) -> Self {
        Self {
            view_type: view_type.to_string(),
        }
    }
}

impl PlatformViewFactory for AndroidPlatformViewFactory {
    fn create(&self, params: &PlatformViewParams) -> Result<Box<dyn PlatformView>, String> {
        let view = AndroidPlatformView::new(&self.view_type, params)?;
        Ok(Box::new(view))
    }

    fn view_type(&self) -> &str {
        &self.view_type
    }
}
