//! Which Android permissions a [`Permission`] stands for and what their grants mean,
//! apart from JNI so that it is tested on the host.

use super::{Permission, PermissionStatus};

const COARSE: &str = "android.permission.ACCESS_COARSE_LOCATION";
const FINE: &str = "android.permission.ACCESS_FINE_LOCATION";
const EXTERNAL: &str = "android.permission.READ_EXTERNAL_STORAGE";
const SELECTED: &str = "android.permission.READ_MEDIA_VISUAL_USER_SELECTED";

/// The permissions to ask for on API level `sdk`. The first is the full grant, any
/// other a partial one. None means there is nothing to ask at that level.
pub(super) fn names(permission: Permission, sdk: i32) -> Vec<&'static str> {
    let one = |name| vec![name];
    match permission {
        Permission::Camera => one("android.permission.CAMERA"),
        Permission::Microphone | Permission::Speech => one("android.permission.RECORD_AUDIO"),
        // Android 12 ignores a request for the fine one alone.
        Permission::LocationWhenInUse => vec![FINE, COARSE],
        Permission::LocationAlways if sdk >= 29 => {
            one("android.permission.ACCESS_BACKGROUND_LOCATION")
        }
        Permission::LocationAlways => vec![FINE, COARSE],
        Permission::Contacts => one("android.permission.READ_CONTACTS"),
        // Android has no separate permission for reminders.
        Permission::Calendar | Permission::Reminders => one("android.permission.READ_CALENDAR"),
        Permission::Photos => media("android.permission.READ_MEDIA_IMAGES", sdk),
        Permission::Videos => media("android.permission.READ_MEDIA_VIDEO", sdk),
        Permission::MediaLibrary | Permission::Audio if sdk >= 33 => {
            one("android.permission.READ_MEDIA_AUDIO")
        }
        Permission::MediaLibrary | Permission::Audio | Permission::Storage => one(EXTERNAL),
        Permission::Sensors => one("android.permission.BODY_SENSORS"),
        Permission::Bluetooth if sdk >= 31 => one("android.permission.BLUETOOTH_CONNECT"),
        Permission::Notification if sdk >= 33 => one("android.permission.POST_NOTIFICATIONS"),
        Permission::Bluetooth | Permission::Notification | Permission::AppTrackingTransparency => {
            Vec::new()
        }
        Permission::SystemAlertWindow => one("android.permission.SYSTEM_ALERT_WINDOW"),
        Permission::InstallPackages => one("android.permission.REQUEST_INSTALL_PACKAGES"),
        Permission::AccessNotificationPolicy => {
            one("android.permission.ACCESS_NOTIFICATION_POLICY")
        }
        Permission::Phone => one("android.permission.READ_PHONE_STATE"),
        Permission::Sms => one("android.permission.READ_SMS"),
    }
}

/// Pictures and videos: their own permissions from Android 13, and from Android 14
/// the user may hand over a selection only.
fn media(name: &'static str, sdk: i32) -> Vec<&'static str> {
    match sdk {
        34.. => vec![name, SELECTED],
        33 => vec![name],
        _ => vec![EXTERNAL],
    }
}

/// The status the grants of [`names`] add up to, or `None` when none is held.
pub(super) fn granted(grants: &[bool]) -> Option<PermissionStatus> {
    match grants {
        [] | [true, ..] => Some(PermissionStatus::Granted),
        [false, partial @ ..] => partial.contains(&true).then_some(PermissionStatus::Limited),
    }
}

/// Whether a request still has to show a dialog. A coarse location can be raised to
/// a precise one; a selection of pictures is an answer.
pub(super) fn must_ask(permission: Permission, status: Option<PermissionStatus>) -> bool {
    let location = matches!(
        permission,
        Permission::LocationWhenInUse | Permission::LocationAlways
    );
    status.is_none() || (location && status == Some(PermissionStatus::Limited))
}

/// What a permission nothing grants is, after a request. Android says no rationale
/// once it will not ask again; an interrupted request is only a refusal.
pub(super) fn refused(answered: bool, rationale: bool) -> PermissionStatus {
    if answered && !rationale {
        PermissionStatus::PermanentlyDenied
    } else {
        PermissionStatus::Denied
    }
}

#[cfg(test)]
mod tests {
    use super::{Permission, PermissionStatus, granted, must_ask, names, refused};

    #[test]
    fn names_follow_the_api_level() {
        let photos = |sdk| names(Permission::Photos, sdk).len();
        assert_eq!(photos(34), 2);
        assert_eq!(photos(33), 1);
        assert_eq!(
            names(Permission::Photos, 32),
            ["android.permission.READ_EXTERNAL_STORAGE"]
        );
        assert!(names(Permission::Notification, 32).is_empty());
        assert!(!names(Permission::Notification, 33).is_empty());
        assert!(names(Permission::Bluetooth, 30).is_empty());
        assert_eq!(names(Permission::LocationWhenInUse, 31).len(), 2);
    }

    #[test]
    fn a_partial_grant_is_limited() {
        assert_eq!(granted(&[]), Some(PermissionStatus::Granted));
        assert_eq!(granted(&[true, false]), Some(PermissionStatus::Granted));
        assert_eq!(granted(&[false, true]), Some(PermissionStatus::Limited));
        assert_eq!(granted(&[false, false]), None);
    }

    #[test]
    fn only_an_unheld_permission_or_a_coarse_location_is_asked_again() {
        let limited = Some(PermissionStatus::Limited);
        assert!(must_ask(Permission::Camera, None));
        assert!(must_ask(Permission::LocationWhenInUse, limited));
        assert!(!must_ask(Permission::Photos, limited));
        assert!(!must_ask(
            Permission::Camera,
            Some(PermissionStatus::Granted)
        ));
    }

    #[test]
    fn refused_for_good_only_when_android_answered_without_a_rationale() {
        assert_eq!(refused(true, false), PermissionStatus::PermanentlyDenied);
        assert_eq!(refused(true, true), PermissionStatus::Denied);
        assert_eq!(refused(false, false), PermissionStatus::Denied);
    }
}
