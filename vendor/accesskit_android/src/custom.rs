// Added by gpui-pocket (c-noblet/gpui-pocket). MIT OR Apache-2.0, as the crate.

//! The custom actions of a node as Android's `AccessibilityAction` ids. Plain data, so
//! `gpui-pocket` also runs these tests on the host.

/// Android takes an id with a zero high byte for one of its own single-flag actions.
/// Resource ids start at `0x01` (framework) and `0x7f` (apps), and TalkBack lists what is
/// above `0x01ff_ffff` in its actions menu.
const CUSTOM_BASE: i32 = 0x0A00_0000;

/// The largest `CustomAction::id` that reaches Android.
pub const MAX_CUSTOM_ACTION_ID: i32 = 0x00FF_FFFF;

/// The `CustomAction::id` whose description names the long press
/// (`Action::ShowContextMenu`) instead of being listed as an action of its own.
pub const LONG_CLICK_LABEL_ID: i32 = i32::MIN;

pub(crate) fn to_android(id: i32) -> Option<i32> {
    (0..=MAX_CUSTOM_ACTION_ID)
        .contains(&id)
        .then_some(CUSTOM_BASE | id)
}

pub(crate) fn from_android(action: i32) -> Option<i32> {
    (action & !MAX_CUSTOM_ACTION_ID == CUSTOM_BASE).then_some(action & MAX_CUSTOM_ACTION_ID)
}

/// What a node's custom actions become.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Plan<'a> {
    pub long_click_label: Option<&'a str>,
    /// Android id and label, in the node's order.
    pub listed: Vec<(i32, &'a str)>,
    /// Ids out of range, which Android would refuse or confuse with its own.
    pub refused: Vec<i32>,
}

pub(crate) fn plan<'a>(actions: impl IntoIterator<Item = (i32, &'a str)>) -> Plan<'a> {
    let mut plan = Plan::default();
    for (id, label) in actions {
        if id == LONG_CLICK_LABEL_ID {
            plan.long_click_label = Some(label);
        } else if let Some(android) = to_android(id) {
            plan.listed.push((android, label));
        } else {
            plan.refused.push(id);
        }
    }
    plan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_go_to_android_and_back() {
        for id in [0, 1, 3, MAX_CUSTOM_ACTION_ID] {
            let android = to_android(id).unwrap();
            assert_ne!(android >> 24, 0);
            assert_eq!(from_android(android), Some(id));
        }
    }

    #[test]
    fn standard_and_resource_ids_are_not_ours() {
        // Click, long click, set selection, `accessibilityActionShowOnScreen`, an app's id.
        for id in [16, 32, 1 << 17, 0x0102_0036, 0x7f0a_0001] {
            assert_eq!(from_android(id), None);
        }
    }

    #[test]
    fn a_node_keeps_its_order_and_names_its_long_press() {
        let actions = [
            (7, "Archive"),
            (LONG_CLICK_LABEL_ID, "delete"),
            (-1, "no"),
            (2, "Pin"),
        ];
        let plan = plan(actions);
        assert_eq!(plan.long_click_label, Some("delete"));
        assert_eq!(
            plan.listed,
            [(CUSTOM_BASE | 7, "Archive"), (CUSTOM_BASE | 2, "Pin")]
        );
        assert_eq!(plan.refused, [-1]);
    }
}
