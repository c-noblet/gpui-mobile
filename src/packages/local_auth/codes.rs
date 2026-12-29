//! What Android's biometric codes mean, apart from JNI so that it is tested on the host.

use super::AuthResult;

/// The result for the code of `onAuthenticationError`, 0 standing for success.
pub(super) fn auth_result(error: i32) -> AuthResult {
    match error {
        0 => AuthResult::Success,
        // Hardware unavailable or absent.
        1 | 12 => AuthResult::ErrorNotAvailable,
        // Locked out, for a while or for good.
        7 | 9 => AuthResult::ErrorLockout,
        // Cancelled by the user or with the button.
        10 | 13 => AuthResult::ErrorUserCancelled,
        11 => AuthResult::ErrorNotEnrolled,
        14 => AuthResult::ErrorPasscodeNotSet,
        _ => AuthResult::ErrorOther,
    }
}

#[cfg(test)]
mod tests {
    use super::{AuthResult, auth_result};

    #[test]
    fn codes_of_the_prompt() {
        assert_eq!(auth_result(0), AuthResult::Success);
        assert_eq!(auth_result(9), AuthResult::ErrorLockout);
        assert_eq!(auth_result(13), AuthResult::ErrorUserCancelled);
        assert_eq!(auth_result(5), AuthResult::ErrorOther);
    }
}
