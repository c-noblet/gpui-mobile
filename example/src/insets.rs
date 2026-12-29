//! The parts of the screen the system covers, in dp.

#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Insets {
    pub top: f32,
    pub bottom: f32,
    pub left: f32,
    pub right: f32,
}

#[cfg(target_os = "android")]
pub(crate) fn safe_area() -> Insets {
    let window = gpui_pocket::android::jni::platform().and_then(|p| p.primary_window());
    window.map_or_else(Insets::default, |window| {
        let safe = window.safe_area_insets_logical();
        Insets {
            top: safe.top,
            bottom: safe.bottom,
            left: safe.left,
            right: safe.right,
        }
    })
}

#[cfg(not(target_os = "android"))]
pub(crate) fn safe_area() -> Insets {
    let (top, bottom, left, right) = gpui_pocket::safe_area_insets();
    Insets {
        top,
        bottom,
        left,
        right,
    }
}
