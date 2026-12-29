use gpui_pocket::packages::url_launcher;

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "url_launcher",
    "URL launcher",
    &[
        Call {
            label: "Can launch web link",
            run: || show(url_launcher::can_launch_url("https://example.com")),
        },
        Call {
            label: "Can launch unknown scheme",
            run: || show(url_launcher::can_launch_url("nobody-handles-this:x")),
        },
        Call {
            label: "Launch web link",
            run: || show(url_launcher::launch_url("https://example.com")),
        },
    ],
);
