//! Named controls and a focus order, for TalkBack and a keyboard.

use gpui::{AnyView, App, Context, Role, Toggled, Window, prelude::*};

use gpui_pocket::a11y_actions::{A11yActions, A11yActionsExt};

use crate::ui;

#[derive(Default)]
struct Accessibility {
    result: String,
    checked: bool,
    switched: bool,
    level: u8,
    live: u8,
}

pub(super) fn build(_window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|_| Accessibility::default()).into()
}

const LEVEL_MAX: u8 = 10;

fn toggled(on: bool) -> Toggled {
    if on { Toggled::True } else { Toggled::False }
}

impl Accessibility {
    fn say(&mut self, result: impl Into<String>, cx: &mut Context<Self>) {
        self.result = result.into();
        log::info!("{}", self.result);
        cx.notify();
    }

    fn set_level(&mut self, level: u8, cx: &mut Context<Self>) {
        self.level = level.min(LEVEL_MAX);
        self.say(format!("level {}", self.level), cx);
    }

    fn step(&mut self, up: bool, cx: &mut Context<Self>) {
        let level = if up {
            self.level.saturating_add(1)
        } else {
            self.level.saturating_sub(1)
        };
        self.set_level(level, cx);
    }

    fn check_box(&self, cx: &mut Context<Self>) -> impl IntoElement {
        ui::control(Role::CheckBox, "Check box")
            .aria_toggled(toggled(self.checked))
            .child(format!("Check box: {}", self.checked))
            .on_click(cx.listener(|this, _, _, cx| {
                this.checked = !this.checked;
                this.say(format!("check box {}", this.checked), cx);
            }))
    }

    fn switch(&self, cx: &mut Context<Self>) -> impl IntoElement {
        ui::control(Role::Switch, "Switch")
            .aria_toggled(toggled(self.switched))
            .child(format!("Switch: {}", self.switched))
            .on_click(cx.listener(|this, _, _, cx| {
                this.switched = !this.switched;
                this.say(format!("switch {}", this.switched), cx);
            }))
    }

    /// A long press and two actions that only a screen reader reaches.
    fn message(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let ran = |what: &'static str| {
            let view = view.clone();
            move |_: &mut Window, app: &mut App| {
                // The screen may be gone by now.
                let _ = view.update(app, |this, screen| this.say(what, screen));
            }
        };

        ui::button("Message")
            .on_click(cx.listener(|this, _, _, cx| this.say("message opened", cx)))
            .a11y_actions(
                A11yActions::new()
                    .long_press("delete the message", ran("long press: delete"))
                    .action("Archive", ran("action: archive"))
                    .action("Mark unread", ran("action: mark unread")),
            )
    }

    fn slider(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity().downgrade();
        let step = move |up: bool| {
            let view = view.clone();
            move |_: Option<&gpui::accesskit::ActionData>, _: &mut Window, app: &mut App| {
                // The screen may be gone by now.
                let _ = view.update(app, |this, screen| this.step(up, screen));
            }
        };

        ui::control(Role::Slider, "Level")
            .aria_numeric_value(f64::from(self.level))
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(f64::from(LEVEL_MAX))
            .on_a11y_action(gpui::accesskit::Action::Increment, step(true))
            .on_a11y_action(gpui::accesskit::Action::Decrement, step(false))
            .child(format!("Level: {} (tap adds one)", self.level))
            .on_click(cx.listener(|this, _, _, cx| this.step(true, cx)))
    }
}

impl Render for Accessibility {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Drawn in this order, focused in the order of their numbers.
        let ordered = [("Third", 3), ("First", 1), ("Second", 2)].map(|(label, index)| {
            ui::button(label).tab_index(index).on_click(
                cx.listener(move |this, _, _, cx| this.say(format!("{label} pressed"), cx)),
            )
        });

        ui::page()
            .child(ui::line("result", format!("result: {}", self.result)))
            .child(
                ui::line("heading", "Controls")
                    .role(Role::Heading)
                    .aria_label("Controls")
                    .aria_level(1),
            )
            .child(self.check_box(cx))
            .child(self.switch(cx))
            .child(self.slider(cx))
            .child(self.message(cx))
            .children(ordered)
            // Two ways to be heard without the focus moving, to compare with TalkBack.
            .child(
                ui::line("live", format!("live region: {}", self.live)).a11y_synthetic_children(
                    |tree| tree.parent_node().set_live(gpui::accesskit::Live::Polite),
                ),
            )
            .child(
                ui::button("Change live text").on_click(cx.listener(|this, _, _, cx| {
                    this.live = this.live.wrapping_add(1);
                    cx.notify();
                })),
            )
            .child(
                ui::button("Announce")
                    .on_click(|_, _, _| gpui_pocket::announce("Announced by Pocket")),
            )
    }
}
