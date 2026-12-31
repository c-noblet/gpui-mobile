//! Why the camera cannot be used.

/// Why the camera cannot be opened or shown. `?` turns it into a `String` where a
/// function returns one.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CameraError {
    /// The app does not have the camera permission.
    PermissionDenied,
    /// The device has no such camera.
    NoCamera,
    /// Another app has the camera, or too many cameras are open.
    InUse,
    /// A policy of the device turned the camera off.
    Disabled,
    /// The camera was given back (the app was paused, or Android took it): call
    /// `start_preview` again.
    Released,
    /// This platform has no camera package.
    Unsupported,
    /// Anything else, with what the platform said.
    Other(String),
}

impl std::fmt::Display for CameraError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::PermissionDenied => "the camera permission is not granted",
            Self::NoCamera => "there is no such camera",
            Self::InUse => "the camera is in use",
            Self::Disabled => "the camera is disabled by a policy of the device",
            Self::Released => {
                "the camera was released (the app was paused, or Android took it away): start \
                 the preview again"
            }
            Self::Unsupported => "camera is only available on iOS and Android",
            Self::Other(message) => message,
        })
    }
}

impl std::error::Error for CameraError {}

impl From<CameraError> for String {
    fn from(error: CameraError) -> Self {
        error.to_string()
    }
}

impl From<String> for CameraError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

#[cfg(any(test, target_os = "android"))]
impl CameraError {
    /// What a Java exception of `openCamera` means: `class: message`, where a
    /// `CameraAccessException` message starts with the name of its reason.
    pub(super) fn from_exception(exception: String) -> Self {
        if exception.contains("CAMERA_IN_USE") || exception.contains("MAX_CAMERAS_IN_USE") {
            Self::InUse
        } else if exception.contains("CAMERA_DISABLED") {
            Self::Disabled
        } else if exception.starts_with("java.lang.SecurityException") {
            Self::PermissionDenied
        } else {
            Self::Other(exception)
        }
    }

    /// What `CameraDevice.StateCallback` reported: the code of `onError`, or -1 for
    /// `onDisconnected`, which is what a camera taken by someone else gets.
    pub(super) fn from_device(code: i32) -> Self {
        match code {
            -1 | 1 | 2 => Self::InUse,
            3 => Self::Disabled,
            _ => Self::Other(format!("the camera failed (error {code})")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CameraError;

    #[test]
    fn what_android_reports_is_told_apart() {
        let exception = |reason: &str| {
            CameraError::from_exception(format!(
                "android.hardware.camera2.CameraAccessException: {reason}: nope"
            ))
        };
        assert_eq!(exception("CAMERA_IN_USE"), CameraError::InUse);
        assert_eq!(exception("MAX_CAMERAS_IN_USE"), CameraError::InUse);
        assert_eq!(exception("CAMERA_DISABLED"), CameraError::Disabled);
        assert_eq!(
            CameraError::from_exception("java.lang.SecurityException: no".into()),
            CameraError::PermissionDenied
        );
        assert_eq!(CameraError::from_device(-1), CameraError::InUse);
        assert_eq!(CameraError::from_device(3), CameraError::Disabled);
        assert!(matches!(CameraError::from_device(4), CameraError::Other(_)));
    }
}
