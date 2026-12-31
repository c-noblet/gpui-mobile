use std::sync::Arc;

use gpui_pocket::packages::camera::{
    self, CameraDescription, CameraHandle, CameraLensDirection, ExposureMode, FlashMode, FocusMode,
    ResolutionPreset,
};
use gpui_pocket::platform_view::PlatformViewHandle;

use super::camera_frames;
use super::state::Held;
use crate::calls::{Call, Outcome, Spec, show};

pub(super) static CAMERA: Held<CameraHandle> = Held::new();

pub(crate) const SPEC: Spec = Spec {
    preview: Some(preview),
    shape: Some(shape),
    live: Some(camera_frames::view),
    leave: Some(|| {
        // The screen is gone, nothing can show an error.
        let _ = dispose();
    }),
    ..Spec::new(
        "camera",
        "Camera",
        &[
            Call {
                label: "List cameras",
                run: list,
            },
            Call {
                label: "Create camera",
                run: || create(CameraLensDirection::Back),
            },
            Call {
                label: "Start preview",
                run: || CAMERA.with(|camera| show(camera::start_preview(camera))),
            },
            Call {
                label: "Stop preview",
                run: || CAMERA.with(|camera| show(camera::stop_preview(camera))),
            },
            Call {
                label: "Start frames",
                run: || {
                    CAMERA.with(|camera| show(camera::start_frames(camera, camera_frames::LARGEST)))
                },
            },
            Call {
                label: "Stop frames",
                run: || CAMERA.with(|camera| show(camera::stop_frames(camera))),
            },
            Call {
                label: "Check camera",
                run: || CAMERA.with(|camera| show(camera::check(camera))),
            },
            Call {
                label: "Take picture",
                run: picture,
            },
            Call {
                label: "Start video",
                run: || CAMERA.with(|camera| show(camera::start_video_recording(camera))),
            },
            Call {
                label: "Stop video",
                run: || CAMERA.with(|camera| Ok(camera::stop_video_recording(camera)?.path)),
            },
            Call {
                label: "Torch on",
                run: || flash(FlashMode::Torch),
            },
            Call {
                label: "Flash off",
                run: || flash(FlashMode::Off),
            },
            Call {
                label: "Lock focus",
                run: || focus(FocusMode::Locked),
            },
            Call {
                label: "Auto focus",
                run: || focus(FocusMode::Auto),
            },
            Call {
                label: "Lock exposure",
                run: || exposure(ExposureMode::Locked),
            },
            Call {
                label: "Auto exposure",
                run: || exposure(ExposureMode::Auto),
            },
            Call {
                label: "Zoom range",
                run: || {
                    CAMERA.with(|camera| {
                        let min = camera::get_min_zoom(camera)?;
                        let max = camera::get_max_zoom(camera)?;
                        Ok(format!("{min} to {max}"))
                    })
                },
            },
            Call {
                label: "Zoom in",
                run: || CAMERA.with(|camera| show(camera::set_zoom(camera, 2.))),
            },
            Call {
                label: "Switch to front",
                run: || {
                    let front = find(CameraLensDirection::Front)?;
                    CAMERA.with(|camera| show(camera::set_camera(camera, &front)))
                },
            },
            Call {
                label: "Dispose camera",
                run: dispose,
            },
        ],
    )
};

fn preview() -> Option<Arc<PlatformViewHandle>> {
    CAMERA.peek(camera::preview_platform_view_handle)
}

fn shape() -> Option<(u32, u32)> {
    CAMERA.peek(|camera| camera::preview_size(camera).ok())
}

fn find(direction: CameraLensDirection) -> Result<CameraDescription, String> {
    let cameras = camera::available_cameras()?;
    cameras
        .into_iter()
        .find(|camera| camera.lens_direction == direction)
        .ok_or_else(|| format!("no {direction:?} camera"))
}

fn list() -> Outcome {
    let cameras = camera::available_cameras()?;
    let described = cameras.iter().map(|camera| {
        format!(
            "{} {:?} {} degrees",
            camera.name, camera.lens_direction, camera.sensor_orientation
        )
    });
    Ok(described.collect::<Vec<_>>().join(", "))
}

fn create(direction: CameraLensDirection) -> Outcome {
    // A second open camera would be refused by Android.
    if CAMERA.lock().is_some() {
        dispose()?;
    }
    let handle = camera::create_camera(&find(direction)?, ResolutionPreset::Medium, false)?;
    let id = handle.id;
    *CAMERA.lock() = Some(handle);
    Ok(format!("camera {id}"))
}

fn picture() -> Outcome {
    CAMERA.with(|camera| {
        let image = camera::take_picture(camera)?;
        Ok(format!(
            "{}x{} at {}",
            image.width, image.height, image.path
        ))
    })
}

fn flash(mode: FlashMode) -> Outcome {
    CAMERA.with(|camera| show(camera::set_flash_mode(camera, mode)))
}

fn focus(mode: FocusMode) -> Outcome {
    CAMERA.with(|camera| show(camera::set_focus_mode(camera, mode)))
}

fn exposure(mode: ExposureMode) -> Outcome {
    CAMERA.with(|camera| show(camera::set_exposure_mode(camera, mode)))
}

fn dispose() -> Outcome {
    let camera = CAMERA.lock().take().ok_or("create it first")?;
    show(camera::dispose(camera))
}
