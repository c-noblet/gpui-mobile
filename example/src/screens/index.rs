use gpui::{Context, IntoElement, prelude::*};

use super::SCREENS;
use crate::app::Root;
use crate::ui;

pub(crate) fn render(cx: &mut Context<Root>) -> impl IntoElement {
    let buttons = SCREENS.iter().map(|screen| {
        ui::button(screen.title())
            .on_click(cx.listener(move |root, _, window, cx| root.open(Some(screen), window, cx)))
    });

    ui::page().children(buttons)
}
