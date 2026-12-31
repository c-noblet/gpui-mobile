// Modified by gpui-pocket (c-noblet/gpui-pocket).
//! Utility packages for common mobile operations.
//!
//! Each package provides a shared API with platform-specific implementations for
//! iOS and Android, behind a feature that is off by default. `clipboard` and
//! `url_launcher` are always built: the system layer uses them.

#[cfg(feature = "package_info")]
pub mod package_info;

#[cfg(feature = "device_info")]
pub mod device_info;

#[cfg(feature = "path_provider")]
pub mod path_provider;

#[cfg(feature = "shared_preferences")]
pub mod shared_preferences;

pub mod url_launcher;

#[cfg(feature = "vibration")]
pub mod vibration;

#[cfg(feature = "connectivity")]
pub mod connectivity;

#[cfg(feature = "network_info")]
pub mod network_info;

#[cfg(feature = "battery")]
pub mod battery;

#[cfg(feature = "share")]
pub mod share;

#[cfg(feature = "sensors")]
pub mod sensors;

#[cfg(feature = "webview")]
pub mod webview;

#[cfg(feature = "file_selector")]
pub mod file_selector;

#[cfg(feature = "image_picker")]
pub mod image_picker;

#[cfg(feature = "camera")]
pub mod camera;

#[cfg(feature = "permission_handler")]
pub mod permission_handler;

#[cfg(feature = "notifications")]
pub mod notifications;

#[cfg(feature = "location")]
pub mod location;

#[cfg(feature = "audio")]
pub mod audio;

#[cfg(feature = "video_player")]
pub mod video_player;

#[cfg(feature = "media_session")]
pub mod media_session;

pub mod clipboard;

#[cfg(feature = "in_app_review")]
pub mod in_app_review;

#[cfg(feature = "local_auth")]
pub mod local_auth;

#[cfg(feature = "contacts")]
pub mod contacts;

#[cfg(feature = "calendar")]
pub mod calendar;

#[cfg(feature = "maps_launcher")]
pub mod maps_launcher;

#[cfg(feature = "maps")]
pub mod maps;

#[cfg(feature = "deeplink")]
pub mod deeplink;

#[cfg(feature = "microphone")]
pub mod microphone;

/// iOS moved the app to the background: frames of before must not pass for new ones.
#[cfg(target_os = "ios")]
pub(crate) fn app_backgrounded() {
    #[cfg(feature = "camera")]
    camera::app_backgrounded();
}

/// Android paused the app: what holds the camera or the microphone gives it back.
#[cfg(target_os = "android")]
pub(crate) fn app_paused() {
    #[cfg(feature = "microphone")]
    microphone::app_paused();
    #[cfg(feature = "camera")]
    camera::app_paused();
}
