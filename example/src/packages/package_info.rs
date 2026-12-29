use gpui_pocket::packages::package_info;

use crate::calls::{Call, Outcome, Spec};

pub(crate) const SPEC: Spec = Spec::new(
    "package_info",
    "Package info",
    &[Call {
        label: "Package info",
        run: info,
    }],
);

fn info() -> Outcome {
    let info = package_info::get_package_info()?;
    Ok(format!(
        "{} {} version {} build {}",
        info.app_name, info.package_name, info.version, info.build_number
    ))
}
