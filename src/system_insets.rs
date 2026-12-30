//! The bottom system inset below Android 11 (API 30), where the keyboard has no inset
//! type of its own: it is part of the system window inset, next to the bars.

/// What the root window insets and the decor view say at one moment, in physical pixels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BottomInsets {
    /// `getSystemWindowInsetBottom`: the bars, or the keyboard while it is up.
    pub system: i32,
    /// `getStableInsetBottom`: the bars, whether they are shown or not.
    pub stable: i32,
    /// The window asks for a hidden navigation bar.
    pub navigation_hidden: bool,
}

/// The bottom edge, split as API 30 reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BottomSplit {
    /// The bars' share of the safe area, which the keyboard does not move.
    pub bars: i32,
    /// What the keyboard covers from the bottom of the window, 0 while it is hidden.
    pub keyboard: i32,
}

/// A system inset larger than the stable one is a keyboard.
pub(crate) fn split_bottom(insets: BottomInsets) -> BottomSplit {
    if insets.system <= insets.stable {
        return BottomSplit {
            bars: insets.system.max(0),
            keyboard: 0,
        };
    }

    let bars = if insets.navigation_hidden {
        0
    } else {
        insets.stable.max(0)
    };
    BottomSplit {
        bars,
        keyboard: insets.system,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(system: i32, stable: i32, navigation_hidden: bool) -> (i32, i32) {
        let split = split_bottom(BottomInsets {
            system,
            stable,
            navigation_hidden,
        });
        (split.bars, split.keyboard)
    }

    #[test]
    fn bars_alone_are_not_a_keyboard() {
        assert_eq!(split(126, 126, false), (126, 0));
    }

    #[test]
    fn a_keyboard_leaves_the_bars_where_they_were() {
        assert_eq!(split(880, 126, false), (126, 880));
    }

    #[test]
    fn hidden_bars_stay_out_of_the_safe_area() {
        assert_eq!(split(0, 126, true), (0, 0));
        assert_eq!(split(880, 126, true), (0, 880));
    }

    #[test]
    fn landscape_with_the_navigation_bar_at_the_side() {
        assert_eq!(split(0, 0, false), (0, 0));
        assert_eq!(split(560, 0, false), (0, 560));
    }

    #[test]
    fn a_rotation_with_the_keyboard_up_depends_on_no_earlier_reading() {
        assert_eq!(split(880, 126, false), (126, 880));
        assert_eq!(split(560, 0, false), (0, 560));
        assert_eq!(split(880, 126, false), (126, 880));
    }
}
