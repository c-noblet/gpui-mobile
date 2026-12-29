use gpui_pocket::packages::image_picker::{
    self, CameraDevice, ImagePickerOptions, ImageSource, PickedFile,
};

use crate::calls::{Call, Outcome, Spec};

pub(crate) const SPEC: Spec = Spec::new(
    "image_picker",
    "Image picker",
    &[
        Call {
            label: "Image from gallery",
            run: || image(ImageSource::Gallery),
        },
        Call {
            label: "Image from camera",
            run: || image(ImageSource::Camera),
        },
        Call {
            label: "Several images",
            run: || {
                let files = image_picker::pick_multi_image(None, None, None)?;
                let names: Vec<&str> = files.iter().map(|file| file.name.as_str()).collect();
                Ok(format!("{}: {}", files.len(), names.join(", ")))
            },
        },
        Call {
            label: "Video from gallery",
            run: || video(ImageSource::Gallery),
        },
        Call {
            label: "Video from camera",
            run: || video(ImageSource::Camera),
        },
    ],
);

fn describe(file: Option<PickedFile>) -> String {
    file.map_or_else(|| "cancelled".into(), |file| file.name)
}

fn image(source: ImageSource) -> Outcome {
    let options = ImagePickerOptions {
        source,
        ..ImagePickerOptions::default()
    };
    Ok(describe(image_picker::pick_image(&options)?))
}

fn video(source: ImageSource) -> Outcome {
    Ok(describe(image_picker::pick_video(
        source,
        CameraDevice::Rear,
    )?))
}
