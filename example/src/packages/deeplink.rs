use std::sync::atomic::{AtomicU32, Ordering};

use gpui_pocket::packages::deeplink;

use crate::calls::{Call, Spec, show, value};

static RECEIVED: AtomicU32 = AtomicU32::new(0);

pub(crate) const SPEC: Spec = Spec::new(
    "deeplink",
    "Deep links",
    &[
        Call {
            label: "Launch link",
            run: || show(deeplink::get_initial_link()),
        },
        Call {
            label: "Latest link",
            run: || value(deeplink::get_latest_link()),
        },
        Call {
            label: "Count new links",
            run: || {
                deeplink::set_deep_link_handler(|_| {
                    RECEIVED.fetch_add(1, Ordering::Relaxed);
                });
                Ok("handler set".into())
            },
        },
        Call {
            label: "Links counted",
            run: || value(RECEIVED.load(Ordering::Relaxed)),
        },
    ],
);
