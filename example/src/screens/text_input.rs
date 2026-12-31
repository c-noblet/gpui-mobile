//! Every keyboard, and what each field receives.

mod field;

use gpui::{AnyView, App, Autocapitalize, Context, Entity, TextInputAction, Window, prelude::*};
use gpui_pocket::KeyboardType;

use crate::ui;
use field::{Field, Traits};

/// How many received events stay on screen.
const LOG_LINES: usize = 8;

const fn traits(label: &'static str, kind: KeyboardType) -> Traits {
    Traits {
        label,
        kind,
        secure: false,
        multiline: false,
        action: TextInputAction::Unspecified,
        capitalize: Autocapitalize::None,
    }
}

const fn capitals(label: &'static str, capitalize: Autocapitalize) -> Traits {
    Traits {
        capitalize,
        ..traits(label, KeyboardType::Default)
    }
}

const fn action(label: &'static str, action: TextInputAction) -> Traits {
    Traits {
        action,
        ..traits(label, KeyboardType::Default)
    }
}

const FIELDS: &[Traits] = &[
    traits("Plain field", KeyboardType::Default),
    capitals("Sentences field", Autocapitalize::Sentences),
    capitals("Words field", Autocapitalize::Words),
    capitals("Characters field", Autocapitalize::Characters),
    traits("Email field", KeyboardType::EmailAddress),
    traits("Phone field", KeyboardType::Phone),
    traits("Number field", KeyboardType::NumberPad),
    traits("URL field", KeyboardType::URL),
    traits("Decimal field", KeyboardType::Decimal),
    Traits {
        multiline: true,
        ..traits("Terminal field", KeyboardType::Terminal)
    },
    Traits {
        secure: true,
        ..traits("Password field", KeyboardType::Default)
    },
    Traits {
        multiline: true,
        ..action("Multi-line field", TextInputAction::Enter)
    },
    action("Done field", TextInputAction::Done),
    action("Go field", TextInputAction::Go),
    action("Search field", TextInputAction::Search),
    action("Send field", TextInputAction::Send),
    action("Next field", TextInputAction::Next),
    action("Previous field", TextInputAction::Previous),
];

#[derive(Default)]
struct Log {
    lines: Vec<String>,
    count: usize,
}

impl Log {
    /// Keeps the last lines, numbered so that a repeat still shows.
    fn add(&mut self, line: String) {
        self.count = self.count.saturating_add(1);
        self.lines.push(format!("{} {line}", self.count));
        if self.lines.len() > LOG_LINES {
            self.lines.remove(0);
        }
    }
}

struct TextScreen {
    log: Entity<Log>,
    fields: Vec<Entity<Field>>,
}

pub(super) fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx: &mut Context<TextScreen>| {
        let log = cx.new(|_| Log::default());
        cx.observe(&log, |_, _, cx| cx.notify()).detach();
        let fields = FIELDS
            .iter()
            .map(|traits| cx.new(|cx| Field::new(traits, log.clone(), cx)))
            .collect();
        TextScreen { log, fields }
    })
    .into()
}

impl Render for TextScreen {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let log = self.log.read(cx).lines.join("\n");

        // The log stays put while the fields scroll under it.
        gpui::div()
            .size_full()
            .flex()
            .flex_col()
            .child(ui::line("log", format!("log:\n{log}")).px_3())
            .child(
                gpui::div()
                    .flex_1()
                    .min_h_0()
                    .child(ui::page().children(self.fields.clone())),
            )
    }
}
