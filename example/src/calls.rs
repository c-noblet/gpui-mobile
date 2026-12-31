//! The screen most features use: one button per call, one result line.

use std::fmt::Debug;
use std::sync::Arc;

use gpui::{AnyView, App, Context, Window, div, prelude::*, px};
use gpui_pocket::platform_view::PlatformViewHandle;
use gpui_pocket::platform_view_element::platform_view_element;

use crate::ui;

pub(crate) type Outcome = Result<String, String>;

pub(crate) struct Call {
    pub label: &'static str,
    pub run: fn() -> Outcome,
}

pub(crate) type Shape = fn() -> Option<(u32, u32)>;

pub(crate) struct Spec {
    pub slug: &'static str,
    pub title: &'static str,
    pub calls: &'static [Call],
    /// The native view to show above the buttons, when there is one.
    pub preview: Option<fn() -> Option<Arc<PlatformViewHandle>>>,
    /// Width and height of the preview, to give it that shape instead of the width
    /// of the screen.
    pub shape: Option<Shape>,
    /// A view of the screen's own, between the preview and the buttons.
    pub live: Option<fn(&mut App) -> AnyView>,
    /// Releases what the screen holds when it is left.
    pub leave: Option<fn()>,
    /// What to show, if anything, when the screen opens and when the window becomes
    /// active again.
    pub news: Option<fn() -> Option<String>>,
}

impl Spec {
    pub(crate) const fn new(
        slug: &'static str,
        title: &'static str,
        calls: &'static [Call],
    ) -> Self {
        Self {
            slug,
            title,
            calls,
            preview: None,
            shape: None,
            live: None,
            leave: None,
            news: None,
        }
    }
}

/// Shows any value a call returns.
pub(crate) fn show<T: Debug, E: ToString>(result: Result<T, E>) -> Outcome {
    result
        .map(|value| format!("{value:?}"))
        .map_err(|error| error.to_string())
}

/// Shows a value of a call that cannot fail.
#[expect(clippy::unnecessary_wraps, reason = "every button returns an Outcome")]
pub(crate) fn value<T: Debug>(value: T) -> Outcome {
    Ok(format!("{value:?}"))
}

const PREVIEW_HEIGHT: f32 = 280.;

pub(crate) struct CallScreen {
    spec: &'static Spec,
    result: String,
    live: Option<AnyView>,
}

impl CallScreen {
    pub(crate) fn new(spec: &'static Spec, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                this.read_news(cx);
            }
        })
        .detach();
        let mut screen = Self {
            spec,
            result: "none".into(),
            live: spec.live.map(|live| live(cx)),
        };
        screen.read_news(cx);
        screen
    }

    fn read_news(&mut self, cx: &mut Context<Self>) {
        if let Some(news) = self.spec.news.and_then(|news| news()) {
            log::info!("{news}");
            self.result = news;
            cx.notify();
        }
    }

    /// Runs a call off GPUI's thread: several wait for the user, and waiting there
    /// deadlocks the Activity. UIKit on the other hand wants the main thread.
    fn run(&mut self, call: &'static Call, cx: &mut Context<Self>) {
        self.result = format!("{}: running", call.label);
        cx.notify();

        let task = if cfg!(target_os = "ios") {
            cx.foreground_executor().spawn(async move { (call.run)() })
        } else {
            cx.background_executor().spawn(async move { (call.run)() })
        };
        cx.spawn(async move |this, async_cx| {
            let outcome = match task.await {
                Ok(value) => format!("{}: ok {value}", call.label),
                Err(error) => format!("{}: error {error}", call.label),
            };
            log::info!("{outcome}");
            // The screen may be gone by now.
            let _ = this.update(async_cx, |this, screen| {
                this.result = outcome;
                screen.notify();
            });
        })
        .detach();
    }
}

impl Render for CallScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview = self.spec.preview.and_then(|preview| preview());
        let shape = self.spec.shape.and_then(|shape| shape());
        let buttons = self.spec.calls.iter().map(|call| {
            ui::button(call.label).on_click(cx.listener(move |this, _, _, cx| this.run(call, cx)))
        });

        ui::page()
            .child(ui::line("result", format!("result: {}", self.result)))
            .children(preview.map(|handle| {
                let element = platform_view_element(handle);
                let element = match shape {
                    Some((width, height)) => {
                        #[expect(clippy::cast_precision_loss, reason = "a camera side")]
                        let ratio = width as f32 / height.max(1) as f32;
                        element.w(px(PREVIEW_HEIGHT * ratio)).h(px(PREVIEW_HEIGHT))
                    }
                    None => element.w_full().h(px(200.)),
                };
                div().flex_none().child(element)
            }))
            .children(self.live.clone())
            .children(buttons)
    }
}
