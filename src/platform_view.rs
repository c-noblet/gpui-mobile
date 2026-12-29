// Modified by the shared fork (c-noblet/gpui-mobile).
//! Platform Views — embedding native views in the GPUI render tree.
//!
//! Platform views allow native UI components (video players, maps, camera
//! previews, web views) to be embedded alongside GPUI-rendered content.
//!
//! ## Architecture
//!
//! This follows Flutter's platform view approach:
//!
//! 1. **`PlatformView`** — trait representing a live native view instance.
//! 2. **`PlatformViewFactory`** — creates `PlatformView` instances by type.
//! 3. **`PlatformViewRegistry`** — global registry of view factories.
//! 4. **`PlatformViewHandle`** — opaque handle for managing a platform view.
//!
//! ## Composition Modes
//!
//! - **Hybrid Composition** (default): The native view is placed in the
//!   platform's view hierarchy and positioned to match the GPUI element's
//!   screen coordinates. Best compatibility, slight performance overhead.
//!
//! - **Texture-based** (future): The native view renders to an offscreen
//!   texture that GPUI composites. Better performance but some input and
//!   accessibility trade-offs.
//!
//! ## Usage
//!
//! ```rust
//! use gpui_pocket::platform_view::{PlatformViewParams, PlatformViewRegistry};
//! # use gpui_pocket::platform_view::{
//! #     PlatformView, PlatformViewBounds, PlatformViewFactory, PlatformViewId,
//! # };
//! # struct MyVideoFactory;
//! # struct MyVideoView(PlatformViewId);
//! # impl PlatformViewFactory for MyVideoFactory {
//! #     fn create(&self, _: &PlatformViewParams) -> Result<Box<dyn PlatformView>, String> {
//! #         Ok(Box::new(MyVideoView(PlatformViewId::next())))
//! #     }
//! #     fn view_type(&self) -> &str {
//! #         "video_player"
//! #     }
//! # }
//! # impl PlatformView for MyVideoView {
//! #     fn id(&self) -> PlatformViewId {
//! #         self.0
//! #     }
//! #     fn view_type(&self) -> &str {
//! #         "video_player"
//! #     }
//! #     fn set_bounds(&self, _: PlatformViewBounds) {}
//! #     fn set_visible(&self, _: bool) {}
//! #     fn set_z_index(&self, _: i32) {}
//! #     fn dispose(&self) {}
//! #     fn is_disposed(&self) -> bool {
//! #         false
//! #     }
//! # }
//!
//! // Register a factory (typically in package init)
//! PlatformViewRegistry::global().register("video_player", Box::new(MyVideoFactory));
//!
//! // Create a view
//! let handle = PlatformViewRegistry::global()
//!     .create_view("video_player", PlatformViewParams::default())
//!     .unwrap();
//! ```

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Unique identifier for a platform view instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlatformViewId(pub u64);

impl PlatformViewId {
    #[expect(missing_docs, reason = "baseline")]
    pub fn next() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(1);
        Self(COUNTER.fetch_add(1, Ordering::Relaxed))
    }
}

impl std::fmt::Display for PlatformViewId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "PlatformView({})", self.0)
    }
}

/// Bounds for positioning a platform view, in logical pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[expect(missing_docs, reason = "baseline")]
pub struct PlatformViewBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Parameters for creating a platform view.
#[derive(Debug, Clone, Default)]
pub struct PlatformViewParams {
    /// Initial bounds in logical pixels.
    pub bounds: PlatformViewBounds,
    /// Creation arguments (type-specific, e.g. video URL, map coordinates).
    pub creation_params: HashMap<String, String>,
}

/// Trait representing a live native platform view.
///
/// Implementors wrap a platform-specific native view (Android `View`,
/// iOS `UIView`) and manage its lifecycle.
pub trait PlatformView: Send + Sync {
    /// Returns the unique identifier for this view.
    fn id(&self) -> PlatformViewId;

    /// Returns the view type string (e.g. "video_player", "map").
    fn view_type(&self) -> &str;

    /// Update the view's position and size to match GPUI layout.
    ///
    /// Called on every frame where the element's bounds have changed.
    /// Coordinates are in logical pixels relative to the window origin.
    fn set_bounds(&self, bounds: PlatformViewBounds);

    /// Place the view at `bounds` and show only the part inside `visible`,
    /// both in logical pixels relative to the window origin.
    ///
    /// The default does not clip.
    fn set_frame(&self, bounds: PlatformViewBounds, visible: PlatformViewBounds) {
        let _ = visible;
        self.set_bounds(bounds);
    }

    /// Show or hide the native view.
    ///
    /// Called when the GPUI element enters/leaves the visible area or
    /// when the view is explicitly hidden.
    fn set_visible(&self, visible: bool);

    /// Set the z-order of the native view.
    ///
    /// Higher values are drawn on top. GPUI content rendered after the
    /// platform view element can overlay it using this mechanism.
    fn set_z_index(&self, z_index: i32);

    /// Dispose of the native view and release all resources.
    ///
    /// After this call, the view must not be used. The native view is
    /// removed from the view hierarchy.
    fn dispose(&self);

    /// Whether the view is currently disposed.
    fn is_disposed(&self) -> bool;
}

/// Factory for creating platform views of a specific type.
///
/// Registered with `PlatformViewRegistry` to handle creation of views
/// matching a particular `view_type` string.
pub trait PlatformViewFactory: Send + Sync {
    /// Create a new platform view with the given parameters.
    ///
    /// Returns `Ok(view)` on success or `Err(message)` if creation fails.
    fn create(&self, params: &PlatformViewParams) -> Result<Box<dyn PlatformView>, String>;

    /// The view type this factory handles (e.g. "video_player").
    fn view_type(&self) -> &str;
}

/// Handle for managing a platform view's lifecycle.
///
/// Wraps a `PlatformView` with convenience methods and automatic
/// disposal on drop.
pub struct PlatformViewHandle {
    view: Box<dyn PlatformView>,
    paints: AtomicU64,
}

impl std::fmt::Debug for PlatformViewHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PlatformViewHandle")
            .field("id", &self.view.id())
            .field("view_type", &self.view.view_type())
            .finish()
    }
}

impl PlatformViewHandle {
    /// Create a new handle wrapping the given view.
    pub fn new(view: Box<dyn PlatformView>) -> Self {
        Self {
            view,
            paints: AtomicU64::new(0),
        }
    }

    /// Counts a paint of the view's element, and says which one it is.
    pub(crate) fn count_paint(&self) -> u64 {
        self.paints.fetch_add(1, Ordering::Relaxed).wrapping_add(1)
    }

    pub(crate) fn paints(&self) -> u64 {
        self.paints.load(Ordering::Relaxed)
    }

    /// Get the view's unique identifier.
    pub fn id(&self) -> PlatformViewId {
        self.view.id()
    }

    /// Get the view type string.
    pub fn view_type(&self) -> &str {
        self.view.view_type()
    }

    /// Update the view's position and size.
    ///
    /// Also updates the global registry's bounds tracking so that
    /// hit-testing reflects the current position.
    pub fn set_bounds(&self, bounds: PlatformViewBounds) {
        self.view.set_bounds(bounds);
        PlatformViewRegistry::global().update_view_bounds(self.view.id(), bounds);
    }

    /// Place the view and clip it to `visible`. Only the visible part takes touches.
    pub fn set_frame(&self, bounds: PlatformViewBounds, visible: PlatformViewBounds) {
        self.view.set_frame(bounds, visible);
        PlatformViewRegistry::global().update_view_bounds(self.view.id(), visible);
    }

    /// Show or hide the view.
    pub fn set_visible(&self, visible: bool) {
        self.view.set_visible(visible);
    }

    /// Set the z-order.
    pub fn set_z_index(&self, z_index: i32) {
        self.view.set_z_index(z_index);
    }

    /// Access the underlying `PlatformView` trait object.
    pub fn inner(&self) -> &dyn PlatformView {
        &*self.view
    }

    /// Dispose of the view explicitly.
    ///
    /// Also removes the view from the global registry's bounds tracking.
    pub fn dispose(&self) {
        PlatformViewRegistry::global().remove_view(self.view.id());
        self.view.dispose();
    }
}

impl Drop for PlatformViewHandle {
    fn drop(&mut self) {
        if !self.view.is_disposed() {
            PlatformViewRegistry::global().remove_view(self.view.id());
            self.view.dispose();
        }
    }
}

/// Global registry of platform view factories.
///
/// Packages register their factories here during initialization.
/// When a GPUI element needs a native view, it looks up the factory
/// by type string and creates an instance.
pub struct PlatformViewRegistry {
    factories: Mutex<HashMap<String, Box<dyn PlatformViewFactory>>>,
    views: Mutex<HashMap<PlatformViewId, PlatformViewBounds>>,
}

impl PlatformViewRegistry {
    /// Get the global registry singleton.
    pub fn global() -> &'static Self {
        static INSTANCE: OnceLock<PlatformViewRegistry> = OnceLock::new();
        INSTANCE.get_or_init(|| Self {
            factories: Mutex::new(HashMap::new()),
            views: Mutex::new(HashMap::new()),
        })
    }

    /// Register a factory for a view type.
    ///
    /// If a factory for this type already exists, it is replaced.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn register(&self, view_type: &str, factory: Box<dyn PlatformViewFactory>) {
        log::info!(
            "PlatformViewRegistry: registered factory for '{}'",
            view_type
        );
        self.factories
            .lock()
            .unwrap()
            .insert(view_type.to_string(), factory);
    }

    /// Unregister a factory for a view type.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn unregister(&self, view_type: &str) {
        self.factories.lock().unwrap().remove(view_type);
    }

    /// Check if a factory is registered for the given view type.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn has_factory(&self, view_type: &str) -> bool {
        self.factories.lock().unwrap().contains_key(view_type)
    }

    /// List all registered view types.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn registered_types(&self) -> Vec<String> {
        self.factories.lock().unwrap().keys().cloned().collect()
    }

    /// Create a platform view of the specified type.
    ///
    /// Returns a `PlatformViewHandle` that manages the view's lifecycle.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn create_view(
        &self,
        view_type: &str,
        params: PlatformViewParams,
    ) -> Result<PlatformViewHandle, String> {
        let factories = self.factories.lock().unwrap();
        let factory = factories
            .get(view_type)
            .ok_or_else(|| format!("No factory registered for view type '{}'", view_type))?;

        let view = factory.create(&params)?;
        let id = view.id();
        let initial_bounds = params.bounds;
        self.views.lock().unwrap().insert(id, initial_bounds);
        log::debug!(
            "PlatformViewRegistry: created view {} of type '{}'",
            id,
            view_type
        );
        Ok(PlatformViewHandle::new(view))
    }

    /// Update the bounds of a tracked platform view.
    ///
    /// Called whenever a platform view's position or size changes. This keeps
    /// the registry's bounds map in sync for hit-testing purposes.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn update_view_bounds(&self, id: PlatformViewId, bounds: PlatformViewBounds) {
        if let Some(entry) = self.views.lock().unwrap().get_mut(&id) {
            *entry = bounds;
        }
    }

    /// Remove a platform view from the registry's tracking.
    ///
    /// Called when a platform view is disposed. After removal the view's
    /// bounds will no longer participate in hit-testing.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn remove_view(&self, id: PlatformViewId) {
        self.views.lock().unwrap().remove(&id);
    }

    /// Check if a point hits any active platform view.
    ///
    /// Returns `true` if the point (in logical pixels, relative to the
    /// window origin) falls within any registered platform view's bounds.
    ///
    /// On Android with `NativeActivity`, all touch events go to the native
    /// surface first rather than to the Java view hierarchy. This method
    /// lets the input handler detect touches on platform views so it can
    /// skip GPUI dispatch and let the native views handle them instead.
    ///
    /// On iOS the OS's `UIView` hit-testing handles this natively, but
    /// this method is available as a consistent cross-platform check.
    #[expect(clippy::iter_over_hash_type, clippy::unwrap_used, reason = "baseline")]
    pub fn hit_test(&self, x: f32, y: f32) -> bool {
        let views = self.views.lock().unwrap();
        for bounds in views.values() {
            if bounds.width > 0.0
                && bounds.height > 0.0
                && x >= bounds.x
                && x <= bounds.x + bounds.width
                && y >= bounds.y
                && y <= bounds.y + bounds.height
            {
                return true;
            }
        }
        false
    }

    /// Stops tracking every view, those of an Activity that is gone.
    #[cfg(target_os = "android")]
    pub(crate) fn forget_views(&self) {
        self.views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
    }

    /// Whether the view is still on screen or waiting to be.
    #[cfg(all(target_os = "android", feature = "webview"))]
    pub(crate) fn contains(&self, id: PlatformViewId) -> bool {
        self.views
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains_key(&id)
    }

    /// Returns the number of currently tracked views.
    ///
    /// Useful for quick checks — if zero, hit-testing can be skipped entirely.
    #[expect(clippy::unwrap_used, reason = "baseline")]
    pub fn active_view_count(&self) -> usize {
        self.views.lock().unwrap().len()
    }
}

/// A view's rectangle in physical pixels: left, top, width and height. Edges are
/// rounded, so that neighbours stay neighbours.
#[cfg_attr(
    not(any(target_os = "android", test)),
    allow(dead_code, reason = "Android places views in physical pixels")
)]
#[expect(clippy::cast_possible_truncation, reason = "screen coordinates")]
pub(crate) fn pixel_rect(bounds: PlatformViewBounds, density: f32) -> [i32; 4] {
    let edge = |value: f32| (value * density).round() as i32;
    let (left, top) = (edge(bounds.x), edge(bounds.y));
    [
        left,
        top,
        edge(bounds.x + bounds.width).saturating_sub(left).max(0),
        edge(bounds.y + bounds.height).saturating_sub(top).max(0),
    ]
}

/// Where to put a view clipped to `visible`, in physical pixels: the rectangle of
/// its container in the window, and that of the view inside the container.
#[cfg_attr(
    not(any(target_os = "android", test)),
    allow(dead_code, reason = "only Android clips")
)]
pub(crate) fn clip_rects(
    bounds: PlatformViewBounds,
    visible: Option<PlatformViewBounds>,
    density: f32,
) -> ([i32; 4], [i32; 4]) {
    let [left, top, width, height] = pixel_rect(bounds, density);
    let Some([l, t, w, h]) = visible.map(|visible| pixel_rect(visible, density)) else {
        return ([left, top, width, height], [0, 0, width, height]);
    };
    let clipped_left = l.max(left);
    let clipped_top = t.max(top);
    let right = l.saturating_add(w).min(left.saturating_add(width));
    let bottom = t.saturating_add(h).min(top.saturating_add(height));
    (
        [
            clipped_left,
            clipped_top,
            right.saturating_sub(clipped_left).max(0),
            bottom.saturating_sub(clipped_top).max(0),
        ],
        [
            left.saturating_sub(clipped_left),
            top.saturating_sub(clipped_top),
            width,
            height,
        ],
    )
}

/// Who a touch gesture belongs to: a native view or GPUI, decided where it starts
/// and kept until the next one, so that neither gets half a gesture.
#[cfg_attr(
    not(any(target_os = "android", test)),
    allow(dead_code, reason = "UIKit routes touches itself")
)]
#[derive(Debug, Default)]
pub(crate) struct TouchOwner {
    native: std::sync::atomic::AtomicBool,
}

#[cfg_attr(
    not(any(target_os = "android", test)),
    allow(dead_code, reason = "UIKit routes touches itself")
)]
impl TouchOwner {
    pub(crate) const fn new() -> Self {
        Self {
            native: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Whether this event goes to the native views. `starts` is the first finger
    /// down; `hit` says whether it is on a view.
    pub(crate) fn to_native(&self, starts: bool, hit: impl FnOnce() -> bool) -> bool {
        if starts {
            self.native.store(hit(), Ordering::Relaxed);
        }
        self.native.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::{PlatformViewBounds, TouchOwner, clip_rects, pixel_rect};

    #[test]
    fn edges_are_rounded_to_pixels() {
        let bounds = |x, width| PlatformViewBounds {
            x,
            y: 0.0,
            width,
            height: 10.0,
        };
        assert_eq!(pixel_rect(bounds(0.3, 10.0), 2.625), [1, 0, 26, 26]);
        let [left, _, width, _] = pixel_rect(bounds(0.0, 10.3), 2.625);
        assert_eq!(pixel_rect(bounds(10.3, 5.0), 2.625)[0], left + width);
        assert_eq!(pixel_rect(bounds(1.0, -3.0), 1.0)[2], 0);
    }

    #[test]
    fn a_view_scrolled_under_the_top_is_cut_and_keeps_its_content_in_place() {
        let at = |y, height| PlatformViewBounds {
            x: 10.0,
            y,
            width: 100.0,
            height,
        };
        assert_eq!(
            clip_rects(at(20.0, 200.0), Some(at(70.0, 150.0)), 2.0),
            ([20, 140, 200, 300], [0, -100, 200, 400])
        );
        assert_eq!(
            clip_rects(at(20.0, 200.0), None, 1.0),
            ([10, 20, 100, 200], [0, 0, 100, 200])
        );
        assert_eq!(
            clip_rects(at(-300.0, 200.0), Some(at(0.0, 0.0)), 1.0).0[3],
            0
        );
    }

    #[test]
    fn a_gesture_stays_where_it_started() {
        let owner = TouchOwner::new();
        assert!(owner.to_native(true, || true));
        assert!(owner.to_native(false, || false));
        assert!(!owner.to_native(true, || false));
        assert!(!owner.to_native(false, || true));
    }
}
