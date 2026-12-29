//! Every screen, in the order the index lists them.

use gpui::{AnyView, App, Window};

use crate::calls::Spec;
use crate::packages;

pub(crate) mod accessibility;
pub(crate) mod index;
mod lifecycle;
mod links;
mod native_view;
mod pickers;
mod text_input;

#[cfg(target_os = "android")]
pub(crate) use lifecycle::count_run;

pub(crate) enum Build {
    Calls(&'static Spec),
    View(fn(&mut Window, &mut App) -> AnyView),
}

/// A screen `gpui://<slug>` opens.
pub(crate) struct Screen {
    slug: &'static str,
    title: &'static str,
    pub build: Build,
}

impl Screen {
    pub(crate) fn slug(&self) -> &'static str {
        match self.build {
            Build::Calls(spec) => spec.slug,
            Build::View(_) => self.slug,
        }
    }

    pub(crate) fn title(&self) -> &'static str {
        match self.build {
            Build::Calls(spec) => spec.title,
            Build::View(_) => self.title,
        }
    }

    pub(crate) fn leave(&self) -> Option<fn()> {
        match self.build {
            Build::Calls(spec) => spec.leave,
            Build::View(_) => None,
        }
    }
}

const fn view(
    slug: &'static str,
    title: &'static str,
    build: fn(&mut Window, &mut App) -> AnyView,
) -> Screen {
    Screen {
        slug,
        title,
        build: Build::View(build),
    }
}

const fn calls(spec: &'static Spec) -> Screen {
    Screen {
        slug: "",
        title: "",
        build: Build::Calls(spec),
    }
}

pub(crate) static SCREENS: &[Screen] = &[
    view("text-input", "Text input", text_input::build),
    view("lifecycle", "Lifecycle and insets", lifecycle::build),
    view("links", "Links and clipboard", links::build),
    view("accessibility", "Accessibility", accessibility::build),
    view("pickers", "File and path pickers", pickers::build),
    calls(&native_view::SPEC),
    calls(&packages::audio::SPEC),
    calls(&packages::battery::SPEC),
    calls(&packages::calendar::SPEC),
    calls(&packages::camera::SPEC),
    calls(&packages::clipboard::SPEC),
    calls(&packages::connectivity::SPEC),
    calls(&packages::contacts::SPEC),
    calls(&packages::deeplink::SPEC),
    calls(&packages::device_info::SPEC),
    calls(&packages::file_selector::SPEC),
    calls(&packages::image_picker::SPEC),
    calls(&packages::in_app_review::SPEC),
    calls(&packages::local_auth::SPEC),
    calls(&packages::location::SPEC),
    calls(&packages::maps::SPEC),
    calls(&packages::maps_launcher::SPEC),
    calls(&packages::media_session::SPEC),
    calls(&packages::microphone::SPEC),
    calls(&packages::network_info::SPEC),
    calls(&packages::notifications::SPEC),
    calls(&packages::package_info::SPEC),
    calls(&packages::path_provider::SPEC),
    calls(&packages::permission_handler::SPEC),
    calls(&packages::sensors::SPEC),
    calls(&packages::share::SPEC),
    calls(&packages::shared_preferences::SPEC),
    calls(&packages::url_launcher::SPEC),
    calls(&packages::vibration::SPEC),
    calls(&packages::video_player::SPEC),
    calls(&packages::webview::SPEC),
];

pub(crate) fn find(slug: &str) -> Option<&'static Screen> {
    SCREENS.iter().find(|screen| screen.slug() == slug)
}
