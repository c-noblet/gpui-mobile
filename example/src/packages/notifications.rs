use gpui_pocket::packages::notifications::{self, Notification, NotificationChannel};

use crate::calls::{Call, Spec, show};

const ID: i32 = 1;

pub(crate) const SPEC: Spec = Spec::new(
    "notifications",
    "Notifications",
    &[
        Call {
            label: "Initialize",
            run: || show(notifications::initialize()),
        },
        Call {
            label: "Show notification",
            run: || {
                show(notifications::show(&Notification {
                    id: ID,
                    title: "gpui-pocket".into(),
                    body: "Notification from the example".into(),
                    channel: NotificationChannel::default(),
                    payload: None,
                }))
            },
        },
        Call {
            label: "Cancel notification",
            run: || show(notifications::cancel(ID)),
        },
        Call {
            label: "Cancel all",
            run: || show(notifications::cancel_all()),
        },
    ],
);
