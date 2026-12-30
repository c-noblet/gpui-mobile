//! The root view: which screen is up, and how to leave it.

use gpui::{AnyView, App, Context, FocusHandle, KeyDownEvent, Window, div, prelude::*, px, rgb};

use crate::screens::{Build, Screen, index};
use crate::{calls::CallScreen, insets, ui};

pub(crate) struct Root {
    screen: Option<(&'static Screen, AnyView)>,
    focus: FocusHandle,
}

impl Root {
    pub(crate) fn new(slug: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_appearance(window, |_, _, cx| cx.notify())
            .detach();
        let mut root = Self {
            screen: None,
            focus: cx.focus_handle(),
        };
        root.open(crate::screens::find(slug), window, cx);
        root
    }

    /// Shows `screen`, or the index for `None`.
    pub(crate) fn open(
        &mut self,
        screen: Option<&'static Screen>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some((Some(leave), _)) = self.screen.take().map(|(old, view)| (old.leave(), view)) {
            leave();
        }
        gpui_pocket::hide_keyboard();
        self.screen = screen.map(|screen| (screen, build(screen, window, cx)));
        // Back arrives as a key, so something under the root must hold the focus.
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            // On the index, Back is left to Android, which leaves the app.
            "back" if self.screen.is_some() => self.open(None, window, cx),
            // Tab walks the controls in their tab order.
            "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
            "tab" => window.focus_next(cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

fn build(screen: &'static Screen, window: &mut Window, cx: &mut App) -> AnyView {
    match screen.build {
        Build::Calls(spec) => cx.new(|cx| CallScreen::new(spec, window, cx)).into(),
        Build::View(view) => view(window, cx),
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dark = matches!(
            window.appearance(),
            gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
        );
        let (background, text) = if dark {
            (0x0012_1212, 0x00ee_eeee)
        } else {
            (0x00ff_ffff, 0x0011_1111)
        };
        // Android 15 draws the app behind the system bars: the icons must contrast with it.
        let icons = if dark {
            gpui_pocket::StatusBarContentStyle::Light
        } else {
            gpui_pocket::StatusBarContentStyle::Dark
        };
        gpui_pocket::set_system_chrome_with_navigation_bar_style(
            &gpui_pocket::SystemChromeStyle {
                status_bar_color: Some(background),
                status_bar_style: icons,
                navigation_bar_color: Some(background),
            },
            icons,
        );
        let safe = insets::safe_area();
        let (title, body) = match &self.screen {
            Some((screen, view)) => (screen.title(), view.clone().into_any_element()),
            None => ("gpui-pocket example", index::render(cx).into_any_element()),
        };

        div()
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(background))
            .text_color(rgb(text))
            .pt(px(safe.top))
            .pb(px(safe.bottom.max(gpui_pocket::keyboard_height())))
            .pl(px(safe.left))
            .pr(px(safe.right))
            .child(ui::line("title", title).px_3())
            .child(div().flex_1().min_h_0().child(body))
    }
}
