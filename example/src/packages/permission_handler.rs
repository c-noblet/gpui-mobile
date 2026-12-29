use gpui_pocket::packages::permission_handler::{self as permissions, Permission};

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "permission_handler",
    "Permissions",
    &[
        Call {
            label: "Check camera",
            run: || show(permissions::check_permission(Permission::Camera)),
        },
        Call {
            label: "Request camera",
            run: || show(permissions::request_permission(Permission::Camera)),
        },
        Call {
            label: "Request camera and microphone",
            run: || {
                show(permissions::request_permissions(&[
                    Permission::Camera,
                    Permission::Microphone,
                ]))
            },
        },
        Call {
            label: "Location service",
            run: || show(permissions::service_status(Permission::LocationWhenInUse)),
        },
        Call {
            label: "Camera rationale",
            run: || {
                show(permissions::should_show_request_rationale(
                    Permission::Camera,
                ))
            },
        },
        Call {
            label: "Open settings",
            run: || show(permissions::open_app_settings()),
        },
    ],
);
