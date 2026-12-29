use gpui_pocket::packages::in_app_review;

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "in_app_review",
    "In-app review",
    &[
        Call {
            label: "Review available",
            run: || show(in_app_review::is_available()),
        },
        Call {
            label: "Request review",
            run: || show(in_app_review::request_review()),
        },
        Call {
            label: "Open store listing",
            run: || {
                let id = "io.github.c_noblet.gpui_pocket.example";
                show(in_app_review::open_store_listing(id))
            },
        },
    ],
);
