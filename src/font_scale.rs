//! The text size the person chose in the system's settings.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

type Callback = Arc<dyn Fn(f32) + Send + Sync>;

/// `f32` bits. `u32::MAX`, a NaN, until the platform says.
static SCALE: AtomicU32 = AtomicU32::new(u32::MAX);
static CALLBACK: Mutex<Option<Callback>> = Mutex::new(None);

/// The system's font scale, 1.0 by default.
///
/// On Android this is `Configuration.fontScale`, the setting itself (up to 2.0
/// on Android 14 and later). Android 14 applies it to `sp` text non-linearly,
/// large text growing less than small text; multiplying every size by this
/// factor, as with GPUI's rem, is linear. It is always 1.0 on iOS and on the
/// desktop.
///
/// The activity needs `fontScale` in its `configChanges`, or a change recreates
/// it and the app starts over.
pub fn font_scale() -> f32 {
    let scale = f32::from_bits(SCALE.load(Ordering::Relaxed));
    if scale.is_nan() { 1.0 } else { scale }
}

/// Registers the function called with the new scale when it changes while the
/// app runs, on GPUI's thread on Android. `None` removes it. The window is
/// redrawn after a change, so a `render` that reads [`font_scale`] needs none.
pub fn set_font_scale_callback(callback: Option<Box<dyn Fn(f32) + Send + Sync>>) {
    *CALLBACK.lock().unwrap_or_else(PoisonError::into_inner) = callback.map(Arc::from);
}

/// Records what the platform reads, and says whether it changed.
#[cfg_attr(
    not(any(target_os = "android", test)),
    allow(dead_code, reason = "only Android reads it")
)]
pub(crate) fn update(scale: f32) -> bool {
    if !(scale.is_finite() && scale > 0.0) {
        return false;
    }
    let before = font_scale();
    SCALE.store(scale.to_bits(), Ordering::Relaxed);
    let changed = (scale - before).abs() > 0.001;
    if changed {
        // Not held during the call, which may replace it.
        let callback = CALLBACK
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if let Some(callback) = callback {
            callback(scale);
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::{font_scale, set_font_scale_callback, update};
    use std::sync::{Arc, Mutex};

    #[test]
    fn only_a_change_is_told() {
        assert!((font_scale() - 1.0).abs() < f32::EPSILON);
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = Arc::clone(&seen);
        set_font_scale_callback(Some(Box::new(move |scale| {
            record.lock().expect("the test's lock").push(scale);
        })));

        assert!(!update(1.0));
        assert!(!update(f32::NAN));
        assert!(update(1.3));
        assert!(!update(1.3));
        set_font_scale_callback(None);

        assert_eq!(*seen.lock().expect("the test's lock"), [1.3]);
        assert!((font_scale() - 1.3).abs() < f32::EPSILON);
    }
}
