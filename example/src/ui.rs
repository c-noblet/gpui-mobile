//! What every screen is built from.

use gpui::{Div, Role, SharedString, Stateful, div, prelude::*, px, rgb};

/// The smallest touch target Android asks for, in dp.
const TOUCH: f32 = 48.;

/// A bordered 48 dp control with a role and a label.
pub(crate) fn control(role: Role, label: impl Into<SharedString>) -> Stateful<Div> {
    let label = label.into();
    div()
        .id(label.clone())
        .role(role)
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .flex()
        .flex_none()
        .items_center()
        .min_h(px(TOUCH))
        .min_w(px(TOUCH))
        .px_3()
        .border_1()
        .border_color(rgb(0x0080_8080))
}

pub(crate) fn button(label: impl Into<SharedString>) -> Stateful<Div> {
    let label = label.into();
    control(Role::Button, label.clone()).child(label)
}

/// A line of text that accessibility tools can read.
pub(crate) fn line(id: &'static str, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    div()
        .id(id)
        .role(Role::Label)
        .aria_value(text.clone())
        .flex_none()
        .child(text)
}

/// A scrolling column, the body of every screen.
pub(crate) fn page() -> Stateful<Div> {
    div()
        .id("page")
        .size_full()
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap_2()
        .p_3()
}
