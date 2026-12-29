use std::sync::Arc;

use gpui_pocket::packages::maps::{LatLng, MapMarker, MapSettings, MapType, MapView};
use gpui_pocket::platform_view::PlatformViewHandle;

use super::state::Held;
use crate::calls::{Call, Outcome, Spec, show};

const EIFFEL_TOWER: LatLng = LatLng {
    latitude: 48.8584,
    longitude: 2.2945,
};

static MAP: Held<MapView> = Held::new();

pub(crate) const SPEC: Spec = Spec {
    preview: Some(preview),
    leave: Some(|| drop(MAP.lock().take())),
    ..Spec::new(
        "maps",
        "Maps",
        &[
            Call {
                label: "Create map",
                run: create,
            },
            Call {
                label: "Set center",
                run: || MAP.with(|map| show(map.set_center(EIFFEL_TOWER))),
            },
            Call {
                label: "Set zoom",
                run: || MAP.with(|map| show(map.set_zoom(15.))),
            },
            Call {
                label: "Satellite",
                run: || MAP.with(|map| show(map.set_map_type(MapType::Satellite))),
            },
            Call {
                label: "Add marker",
                run: || MAP.with(|map| show(map.add_marker(&marker()))),
            },
            Call {
                label: "Remove marker",
                run: || MAP.with(|map| show(map.remove_marker("tower"))),
            },
            Call {
                label: "Clear markers",
                run: || MAP.with(|map| show(map.clear_markers())),
            },
            Call {
                label: "Dispose map",
                run: || {
                    MAP.lock().take().ok_or("create it first")?.dispose();
                    Ok("disposed".into())
                },
            },
        ],
    )
};

fn preview() -> Option<Arc<PlatformViewHandle>> {
    MAP.lock().as_ref().and_then(MapView::platform_view_handle)
}

fn create() -> Outcome {
    // Drop the old view first, so that only one is on screen.
    drop(MAP.lock().take());
    let map = MapView::new(MapSettings::default())?;
    *MAP.lock() = Some(map);
    Ok("created".into())
}

fn marker() -> MapMarker {
    MapMarker {
        id: "tower".into(),
        position: EIFFEL_TOWER,
        title: Some("Tower".into()),
        snippet: None,
    }
}
