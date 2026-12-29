use gpui_pocket::packages::clipboard;

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "clipboard",
    "Clipboard",
    &[
        Call {
            label: "Set text",
            run: || show(clipboard::set_text("set by the clipboard screen")),
        },
        Call {
            label: "Get text",
            run: || show(clipboard::get_text()),
        },
        Call {
            label: "Has text",
            run: || show(clipboard::has_text()),
        },
    ],
);
