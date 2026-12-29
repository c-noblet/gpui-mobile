// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! One plain screen per system feature and per Package of gpui-pocket.
//! `docs/checks.md` says what to do on each.

#![cfg_attr(
    not(any(target_os = "ios", target_os = "android")),
    allow(dead_code, reason = "the screens only run on a phone")
)]

mod app;
mod calls;
mod insets;
#[cfg(target_os = "ios")]
mod ios_log;
mod packages;
mod screens;
mod ui;

#[cfg(any(target_os = "ios", target_os = "android"))]
use gpui::{App, WindowOptions, prelude::*};

/// The screen a `gpui://<screen>` launch link names, else the index.
#[cfg(any(target_os = "ios", target_os = "android"))]
fn linked_screen() -> String {
    let link = gpui_pocket::packages::deeplink::get_initial_link();
    let link = link.ok().flatten().unwrap_or_default();
    let screen = link.strip_prefix("gpui://").unwrap_or_default();
    screen.trim_end_matches('/').to_string()
}

#[cfg(any(target_os = "ios", target_os = "android"))]
fn open_window(cx: &mut App) {
    let screen = linked_screen();
    // Dropping a pending window task cancels the request, hence the detach.
    cx.open_window(WindowOptions::default(), move |window, cx| {
        cx.new(|cx| app::Root::new(&screen, window, cx))
    })
    .detach_and_log_err(cx);
    cx.activate(true);
}

/// Called by `android-activity` on a thread of its own, once per Activity.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    use gpui_pocket::android::jni;

    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("gpui-pocket-example"),
    );
    jni::install_panic_hook();
    screens::count_run();

    let _platform = jni::init_platform(&app);
    let Some(platform) = jni::shared_platform() else {
        log::error!("no platform");
        return;
    };
    // Blocks for as long as the Activity lives.
    gpui::Application::with_platform(platform.into_rc()).run(open_window);
}

/// Called from `main.m` before the GPUI run loop starts.
#[cfg(target_os = "ios")]
#[unsafe(no_mangle)]
pub extern "C" fn gpui_ios_register_app() {
    ios_log::init();
    gpui_pocket::ios::ffi::set_app_callback(Box::new(open_window));
}

/// Entry point of the binary target.
#[cfg(target_os = "ios")]
pub fn ios_main() {
    gpui_ios_register_app();
    gpui_pocket::ios::ffi::run_app();
}
