use gpui_pocket::packages::connectivity;

use crate::calls::{Call, Spec, value};

pub(crate) const SPEC: Spec = Spec::new(
    "connectivity",
    "Connectivity",
    &[Call {
        label: "Check connectivity",
        run: || value(connectivity::check_connectivity()),
    }],
);
