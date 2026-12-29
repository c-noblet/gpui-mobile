//! State across a recreation, insets and appearance.

use std::sync::atomic::{AtomicU32, Ordering};

use gpui::{AnyView, App, Context, Window, prelude::*};

use crate::{insets, ui};

// Statics outlive the Activity, not the process.
static COUNT: AtomicU32 = AtomicU32::new(0);
static RUNS: AtomicU32 = AtomicU32::new(0);

/// Counts one run of the entry point: Android recreating the Activity adds one.
#[cfg_attr(
    not(target_os = "android"),
    allow(dead_code, reason = "only Android recreates")
)]
pub(crate) fn count_run() {
    RUNS.fetch_add(1, Ordering::Relaxed);
}

struct Lifecycle;

pub(super) fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx: &mut Context<Lifecycle>| {
        cx.observe_window_activation(window, |_, _, cx| cx.notify())
            .detach();
        Lifecycle
    })
    .into()
}

impl Render for Lifecycle {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let safe = insets::safe_area();
        let size = window.viewport_size();
        let count = COUNT.load(Ordering::Relaxed);
        let runs = RUNS.load(Ordering::Relaxed);

        ui::page()
            .child(ui::line("count", format!("count: {count}")))
            .child(ui::line("runs", format!("entry point runs: {runs}")))
            .child(ui::line(
                "safe-area",
                format!(
                    "safe area: top {:.0} bottom {:.0} left {:.0} right {:.0}",
                    safe.top, safe.bottom, safe.left, safe.right
                ),
            ))
            .child(ui::line(
                "keyboard",
                format!("keyboard inset: {:.0}", window.insets().ime.bottom.as_f32()),
            ))
            .child(ui::line(
                "keyboard-height",
                format!("keyboard height: {:.0}", gpui_pocket::keyboard_height()),
            ))
            .child(ui::line(
                "size",
                format!(
                    "window: {:.0} x {:.0}",
                    size.width.as_f32(),
                    size.height.as_f32()
                ),
            ))
            .child(ui::line(
                "appearance",
                format!("appearance: {:?}", window.appearance()),
            ))
            .child(ui::line(
                "font-scale",
                format!("font scale: {:.2}", gpui_pocket::font_scale()),
            ))
            .child(ui::line(
                "active",
                format!("window active: {}", window.is_window_active()),
            ))
            .child(ui::button("Add one").on_click(cx.listener(|_, _, _, cx| {
                COUNT.fetch_add(1, Ordering::Relaxed);
                cx.notify();
            })))
            .child(ui::button("Show keyboard").on_click(|_, _, _| gpui_pocket::show_keyboard()))
            .child(ui::button("Hide keyboard").on_click(|_, _, _| gpui_pocket::hide_keyboard()))
    }
}
