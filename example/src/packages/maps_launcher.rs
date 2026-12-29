use gpui_pocket::packages::maps_launcher;

use crate::calls::{Call, Spec, show};

const LATITUDE: f64 = 48.8584;
const LONGITUDE: f64 = 2.2945;

pub(crate) const SPEC: Spec = Spec::new(
    "maps_launcher",
    "Maps launcher",
    &[
        Call {
            label: "Maps available",
            run: || show(maps_launcher::is_available()),
        },
        Call {
            label: "Open coordinates",
            run: || {
                show(maps_launcher::open_coordinates(
                    LATITUDE,
                    LONGITUDE,
                    Some("Tower"),
                ))
            },
        },
        Call {
            label: "Open search",
            run: || show(maps_launcher::open_query("Eiffel Tower")),
        },
        Call {
            label: "Open directions",
            run: || {
                show(maps_launcher::open_directions(
                    LATITUDE,
                    LONGITUDE,
                    Some("Tower"),
                ))
            },
        },
    ],
);
