use gpui_pocket::packages::path_provider;

use crate::calls::{Call, Spec, show};

pub(crate) const SPEC: Spec = Spec::new(
    "path_provider",
    "Paths",
    &[
        Call {
            label: "Temporary directory",
            run: || show(path_provider::temporary_directory()),
        },
        Call {
            label: "Documents directory",
            run: || show(path_provider::documents_directory()),
        },
        Call {
            label: "Cache directory",
            run: || show(path_provider::cache_directory()),
        },
        Call {
            label: "Support directory",
            run: || show(path_provider::support_directory()),
        },
    ],
);
