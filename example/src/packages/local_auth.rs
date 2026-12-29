use gpui_pocket::packages::local_auth;

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "local_auth",
    "Local authentication",
    &[
        Call {
            label: "Device supported",
            run: || show(local_auth::is_device_supported()),
        },
        Call {
            label: "Can authenticate",
            run: || show(local_auth::can_authenticate()),
        },
        Call {
            label: "Biometrics",
            run: || show(local_auth::get_available_biometrics()),
        },
        Call {
            label: "Authenticate",
            run: || show(local_auth::authenticate("Check from the example")),
        },
    ],
);
