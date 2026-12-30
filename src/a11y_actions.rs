//! A labelled long press and custom actions for one element, for a screen reader.
//!
//! GPUI declares them in two places (`on_a11y_action` and the node's custom actions),
//! with ids the app would have to allocate and match itself.
//!
//! ```ignore
//! div()
//!     .id("message")
//!     .role(Role::Button)
//!     .aria_label("Message from Ada")
//!     .a11y_actions(
//!         A11yActions::new()
//!             .long_press("delete", |_window, _cx| log::info!("delete"))
//!             .action("Archive", |_window, _cx| log::info!("archive")),
//!     )
//! ```
//!
//! Android: TalkBack says "double-tap and hold to delete" and lists "Archive" in its
//! actions menu. iOS: `accesskit_ios` 0.1.2 exposes neither, so VoiceOver offers nothing.
//! Neither gives a touch long press: GPUI's own events do that.

use gpui::accesskit::{Action, ActionData, CustomAction};
use gpui::{App, SharedString, StatefulInteractiveElement, Window};

/// The `CustomAction::id` whose description names an element's long press
/// (`Action::ShowContextMenu`) on Android. For an app that declares its nodes itself.
pub const LONG_PRESS_LABEL_ID: i32 = i32::MIN;

/// The largest `CustomAction::id` Android gets. Ids from 0 up to this one are listed.
pub const MAX_CUSTOM_ACTION_ID: i32 = 0x00FF_FFFF;

type Handler = Box<dyn FnMut(&mut Window, &mut App)>;

/// What a screen reader can do with an element besides activating it.
#[derive(Default)]
pub struct A11yActions {
    long_press: Option<(SharedString, Handler)>,
    actions: Vec<(SharedString, Handler)>,
}

impl A11yActions {
    /// Nothing declared yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// The long press, named by what it does: "delete" is read "double-tap and hold to delete".
    #[must_use]
    pub fn long_press(
        mut self,
        label: impl Into<SharedString>,
        run: impl FnMut(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.long_press = Some((label.into(), Box::new(run)));
        self
    }

    /// One more entry of the screen reader's actions menu.
    #[must_use]
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        run: impl FnMut(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.actions.push((label.into(), Box::new(run)));
        self
    }

    /// The node's custom actions: an action's id is its place among them.
    fn declared(&self) -> Vec<CustomAction> {
        let long_press = self
            .long_press
            .iter()
            .map(|(label, _)| (LONG_PRESS_LABEL_ID, label));
        let listed = (0..).zip(self.actions.iter().map(|(label, _)| label));
        long_press
            .chain(listed)
            .map(|(id, label)| CustomAction {
                id,
                description: label.as_ref().into(),
            })
            .collect()
    }
}

/// Declares [`A11yActions`] on an element that has an id and a role.
pub trait A11yActionsExt: StatefulInteractiveElement {
    /// Adds the long press and the actions to the element's node. It sets the element's
    /// `a11y_synthetic_children`, which holds one closure: a later call replaces this one.
    #[must_use]
    fn a11y_actions(mut self, actions: A11yActions) -> Self {
        let declared = actions.declared();
        if let Some((_, mut run)) = actions.long_press {
            self = self.on_a11y_action(Action::ShowContextMenu, move |_, window, cx| {
                run(window, cx);
            });
        }
        if !actions.actions.is_empty() {
            let mut handlers = actions.actions;
            self = self.on_a11y_action(Action::CustomAction, move |data, window, cx| {
                let Some(&ActionData::CustomAction(id)) = data else {
                    return;
                };
                let handler = usize::try_from(id).ok().and_then(|i| handlers.get_mut(i));
                match handler {
                    Some((_, run)) => run(window, cx),
                    None => log::warn!("no custom action {id} on this element"),
                }
            });
        }
        self.a11y_synthetic_children(move |tree| {
            for action in declared {
                tree.parent_node().push_custom_action(action);
            }
        })
    }
}

impl<T: StatefulInteractiveElement> A11yActionsExt for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_long_press_label_and_the_actions_get_their_ids() {
        let actions = A11yActions::new()
            .action("Archive", |_, _| {})
            .long_press("delete", |_, _| {})
            .action("Pin", |_, _| {});
        let declared: Vec<_> = actions
            .declared()
            .into_iter()
            .map(|a| (a.id, String::from(a.description)))
            .collect();
        assert_eq!(
            declared,
            [
                (LONG_PRESS_LABEL_ID, "delete".to_owned()),
                (0, "Archive".to_owned()),
                (1, "Pin".to_owned()),
            ]
        );
    }
}
