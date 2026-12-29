//! Links and clipboard through GPUI, as an app uses them.

use gpui::{AnyView, App, ClipboardItem, Context, Window, prelude::*};
use gpui_pocket::packages::deeplink;

use crate::ui;

const COPIED: &str = "copied from the gpui-pocket example";

struct Action {
    label: &'static str,
    run: fn(&mut App) -> String,
}

const ACTIONS: &[Action] = &[
    Action {
        label: "Open web link",
        run: |cx| open(cx, "https://example.com"),
    },
    Action {
        label: "Open mail link",
        run: |cx| open(cx, "mailto:someone@example.com"),
    },
    // Pocket only hands http, https and mailto to the system.
    Action {
        label: "Open refused link",
        run: |cx| open(cx, "file:///sdcard/refused"),
    },
    Action {
        label: "Copy",
        run: |cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(COPIED.into()));
            format!("copied {COPIED}")
        },
    },
    Action {
        label: "Paste",
        run: |cx| {
            let text = cx.read_from_clipboard().and_then(|item| item.text());
            format!("pasted {text:?}")
        },
    },
    Action {
        label: "Incoming link",
        run: |_| {
            format!(
                "launch {:?}, latest {:?}",
                deeplink::get_initial_link(),
                deeplink::get_latest_link()
            )
        },
    },
];

fn open(cx: &mut App, url: &str) -> String {
    cx.open_url(url);
    format!("asked to open {url}")
}

#[derive(Default)]
struct Links {
    result: String,
}

pub(super) fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Links::default()).into()
}

impl Render for Links {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = ACTIONS.iter().map(|action| {
            ui::button(action.label).on_click(cx.listener(move |this, _, _, cx| {
                this.result = (action.run)(cx);
                log::info!("{}", this.result);
                cx.notify();
            }))
        });

        ui::page()
            .child(ui::line("result", format!("result: {}", self.result)))
            .children(buttons)
    }
}
