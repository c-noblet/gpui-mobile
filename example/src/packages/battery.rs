use gpui_pocket::packages::battery;

use crate::calls::{Call, Spec, value};

pub(crate) const SPEC: Spec = Spec::new(
    "battery",
    "Battery",
    &[
        Call {
            label: "Battery level",
            run: || value(battery::battery_level()),
        },
        Call {
            label: "Battery state",
            run: || value(battery::battery_state()),
        },
        Call {
            label: "Save mode",
            run: || value(battery::is_battery_save_mode()),
        },
        Call {
            label: "All battery info",
            run: || {
                let info = battery::battery_info();
                Ok(format!(
                    "level {} state {:?} save mode {}",
                    info.level, info.state, info.is_battery_save_mode
                ))
            },
        },
    ],
);
