use gpui_pocket::packages::device_info;

use crate::calls::{Call, Outcome, Spec};

pub(crate) const SPEC: Spec = Spec::new(
    "device_info",
    "Device info",
    &[Call {
        label: "Device info",
        run: info,
    }],
);

fn info() -> Outcome {
    let device = device_info::get_device_info()?;
    Ok(format!(
        "{} {} OS {} name {} physical {}",
        device.manufacturer,
        device.model,
        device.os_version,
        device.device_name,
        device.is_physical_device
    ))
}

/// Refuses to touch private data anywhere but on an emulator.
pub(super) fn emulator_only() -> Result<(), String> {
    if device_info::get_device_info()?.is_physical_device {
        return Err("only runs on an emulator with made-up data".into());
    }
    Ok(())
}
