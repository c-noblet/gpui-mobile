use gpui_pocket::packages::location::{self, LocationSettings, Position};

use crate::calls::{Call, Spec, show, value};

pub(crate) const SPEC: Spec = Spec::new(
    "location",
    "Location",
    &[
        Call {
            label: "Service enabled",
            run: || show(location::is_location_service_enabled()),
        },
        Call {
            label: "Current position",
            run: || {
                let position = location::get_current_position(&LocationSettings::default())?;
                Ok(describe(&position))
            },
        },
        Call {
            label: "Last known position",
            run: || {
                let position = location::get_last_known_position()?;
                Ok(position.map_or_else(|| "None".into(), |position| describe(&position)))
            },
        },
        Call {
            label: "Distance",
            run: || {
                value(location::distance_between(
                    48.8566, 2.3522, 51.5074, -0.1278,
                ))
            },
        },
        Call {
            label: "Bearing",
            run: || value(location::bearing_between(48.8566, 2.3522, 51.5074, -0.1278)),
        },
    ],
);

fn describe(position: &Position) -> String {
    format!(
        "latitude {:.4} longitude {:.4} accuracy {:.0} m",
        position.latitude, position.longitude, position.accuracy
    )
}
