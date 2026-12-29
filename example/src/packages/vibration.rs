use gpui_pocket::packages::vibration::{self, HapticFeedback};

use crate::calls::{Call, Outcome, Spec, show, value};

pub(crate) const SPEC: Spec = Spec::new(
    "vibration",
    "Vibration",
    &[
        Call {
            label: "Can vibrate",
            run: || value(vibration::can_vibrate()),
        },
        Call {
            label: "Vibrate",
            run: || show(vibration::vibrate(300)),
        },
        Call {
            label: "Haptic light",
            run: || haptic(HapticFeedback::Light),
        },
        Call {
            label: "Haptic medium",
            run: || haptic(HapticFeedback::Medium),
        },
        Call {
            label: "Haptic heavy",
            run: || haptic(HapticFeedback::Heavy),
        },
        Call {
            label: "Haptic selection",
            run: || haptic(HapticFeedback::Selection),
        },
        Call {
            label: "Haptic success",
            run: || haptic(HapticFeedback::Success),
        },
        Call {
            label: "Haptic warning",
            run: || haptic(HapticFeedback::Warning),
        },
        Call {
            label: "Haptic error",
            run: || haptic(HapticFeedback::Error),
        },
    ],
);

fn haptic(feedback: HapticFeedback) -> Outcome {
    show(vibration::haptic_feedback(feedback))
}
