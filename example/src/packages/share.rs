use gpui_pocket::packages::share;

use crate::calls::{Call, Spec, show};

const TEXT: &str = "shared by the gpui-pocket example";

pub(crate) const SPEC: Spec = Spec::new(
    "share",
    "Share",
    &[
        Call {
            label: "Share text",
            run: || show(share::share_text(TEXT, Some("A subject"))),
        },
        Call {
            label: "Share with title",
            run: || {
                show(share::share_text_with_title(
                    TEXT,
                    Some("A subject"),
                    Some("A title"),
                ))
            },
        },
        Call {
            label: "Share address",
            run: || show(share::share_uri("https://example.com")),
        },
    ],
);
