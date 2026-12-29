use gpui_pocket::packages::shared_preferences::SharedPreferences;

use crate::calls::{Call, Spec, show, value};

pub(crate) const SPEC: Spec = Spec::new(
    "shared_preferences",
    "Preferences",
    &[
        Call {
            label: "Set string",
            run: || show(store().set_string("string", "kept")),
        },
        Call {
            label: "Get string",
            run: || value(store().get_string("string")),
        },
        Call {
            label: "Set number",
            run: || show(store().set_int("number", 42)),
        },
        Call {
            label: "Get number",
            run: || value(store().get_int("number")),
        },
        Call {
            label: "Set flag",
            run: || show(store().set_bool("flag", true)),
        },
        Call {
            label: "Get flag",
            run: || value(store().get_bool("flag")),
        },
        Call {
            label: "Has string",
            run: || value(store().contains_key("string")),
        },
        Call {
            label: "Remove string",
            run: || show(store().remove("string")),
        },
        Call {
            label: "Clear all",
            run: || show(store().clear()),
        },
    ],
);

fn store() -> SharedPreferences {
    SharedPreferences::instance()
}
