// Modified by the shared fork (c-noblet/gpui-mobile).
//! GPUI element for embedding native platform views.
//!
//! `platform_view_element` makes a GPUI element that reserves layout space for
//! a native view (Android `View` or iOS `UIView`) and synchronizes its
//! position and size during the paint phase.
//!
//! ## Usage
//!
//! ```rust
//! use gpui::{div, IntoElement, ParentElement, Styled};
//! use gpui_pocket::platform_view_element::platform_view_element;
//! use gpui_pocket::platform_view::PlatformViewHandle;
//! use std::sync::Arc;
//!
//! fn my_component(handle: Arc<PlatformViewHandle>) -> impl IntoElement {
//!     div()
//!         .flex()
//!         .child(platform_view_element(handle).size_full())
//! }
//! ```

use crate::platform_view::{PlatformViewBounds, PlatformViewHandle};
use gpui::{Bounds, ElementId, ParentElement, Pixels, Styled, Window, div, px};
use std::sync::Arc;

/// Create a GPUI element that hosts a native platform view.
///
/// The element reserves layout space and updates the platform view's
/// position and size on every paint. On Android the view is clipped to the
/// part of the element that GPUI shows (its content mask), so it does not cover
/// what is around a scrolled list; iOS does not clip it yet. It is hidden when
/// no part shows and when the element is no longer painted.
///
/// A native view is above everything GPUI draws: a menu, a dialog or a label
/// painted over the element stays under it, and so do rounded corners and
/// opacity. It also follows a scroll a frame or so late.
///
/// The returned element can be styled with `.w()`, `.h()`, `.size()`,
/// `.flex_grow(1.)`, etc. to control how much space it occupies in the layout.
pub fn platform_view_element(handle: Arc<PlatformViewHandle>) -> gpui::Div {
    div().child(
        gpui::canvas(
            // Prepaint: capture bounds
            move |bounds, _window, _cx| bounds,
            // Paint: synchronize native view position
            move |_bounds, prepaint_bounds, window, _cx| {
                let shown = prepaint_bounds.intersect(&window.content_mask().bounds);
                handle.set_frame(logical(prepaint_bounds), logical(shown));
                handle.set_visible(shown.size.width > px(0.) && shown.size.height > px(0.));
                hide_when_not_painted(&handle, window);
            },
        )
        .size_full(),
    )
}

fn logical(bounds: Bounds<Pixels>) -> PlatformViewBounds {
    PlatformViewBounds {
        x: bounds.origin.x.as_f32(),
        y: bounds.origin.y.as_f32(),
        width: bounds.size.width.as_f32(),
        height: bounds.size.height.as_f32(),
    }
}

/// Kept in GPUI's element state, which is dropped after the first frame that does
/// not paint the element: left out of the tree, or scrolled out of a `list`.
struct Painted {
    handle: Arc<PlatformViewHandle>,
    paint: u64,
}

impl Drop for Painted {
    fn drop(&mut self) {
        // Painted since, under another parent: the view belongs there now.
        if self.handle.paints() == self.paint {
            self.handle.set_visible(false);
        }
    }
}

fn hide_when_not_painted(handle: &Arc<PlatformViewHandle>, window: &mut Window) {
    let paint = handle.count_paint();
    let id = ElementId::NamedInteger("platform-view".into(), handle.id().0);
    window.with_global_id(id, |id, window| {
        window.with_element_state(id, |state: Option<Painted>, _| {
            let mut state = state.unwrap_or_else(|| Painted {
                handle: handle.clone(),
                paint,
            });
            state.paint = paint;
            ((), state)
        });
    });
}

/// A higher-level wrapper that creates the platform view from the registry
/// and manages its lifecycle.
///
/// The view is created on first render and disposed when dropped.
pub struct ManagedPlatformView {
    handle: Option<Arc<PlatformViewHandle>>,
    view_type: String,
    creation_params: std::collections::HashMap<String, String>,
}

impl ManagedPlatformView {
    /// Create a new managed platform view for the given type.
    pub fn new(view_type: impl Into<String>) -> Self {
        Self {
            handle: None,
            view_type: view_type.into(),
            creation_params: std::collections::HashMap::new(),
        }
    }

    /// Add a creation parameter.
    pub fn with_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.creation_params.insert(key.into(), value.into());
        self
    }

    /// Get or create the platform view handle.
    pub fn ensure_created(&mut self) -> Result<Arc<PlatformViewHandle>, String> {
        if let Some(handle) = &self.handle {
            return Ok(handle.clone());
        }

        let registry = crate::platform_view::PlatformViewRegistry::global();
        let params = crate::platform_view::PlatformViewParams {
            bounds: PlatformViewBounds::default(),
            creation_params: self.creation_params.clone(),
        };

        let handle = Arc::new(registry.create_view(&self.view_type, params)?);
        self.handle = Some(handle.clone());
        Ok(handle)
    }

    /// Get the handle if the view has been created.
    pub fn handle(&self) -> Option<&Arc<PlatformViewHandle>> {
        self.handle.as_ref()
    }

    /// Render the platform view element.
    ///
    /// Returns a div with an error message if the view fails to create.
    pub fn render(&mut self) -> gpui::Div {
        match self.ensure_created() {
            Ok(handle) => platform_view_element(handle),
            Err(e) => {
                log::error!("Failed to create platform view '{}': {}", self.view_type, e);
                div()
            }
        }
    }
}

impl Drop for ManagedPlatformView {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            handle.dispose();
        }
    }
}
