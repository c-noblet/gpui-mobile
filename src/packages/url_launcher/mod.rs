// Modified by the shared fork (c-noblet/gpui-mobile).

//! URL launching (open URLs in the system browser or other apps).

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;

/// Attempt to launch the given URL.
///
/// Returns `Ok(true)` if the URL was opened successfully, `Ok(false)` if the
/// system could not handle the URL scheme.
pub fn launch_url(url: &str) -> Result<bool, String> {
    #[cfg(target_os = "ios")]
    {
        ios::launch_url(url)
    }
    #[cfg(target_os = "android")]
    {
        android::launch_url(url)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = url;
        Err("url_launcher is only available on iOS and Android".into())
    }
}

/// The URL `cx.open_url` may hand to the system: `http`, `https` and `mailto` only,
/// because links come from untrusted text. The scheme is lowercased, as Android
/// matches it case-sensitively.
#[cfg(any(target_os = "android", test))]
pub(crate) fn system_url(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once(':')?;
    let scheme = scheme.to_ascii_lowercase();
    matches!(scheme.as_str(), "http" | "https" | "mailto").then(|| format!("{scheme}:{rest}"))
}

/// Check whether the given URL can be handled by an installed app.
pub fn can_launch_url(url: &str) -> Result<bool, String> {
    #[cfg(target_os = "ios")]
    {
        ios::can_launch_url(url)
    }
    #[cfg(target_os = "android")]
    {
        android::can_launch_url(url)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = url;
        Err("url_launcher is only available on iOS and Android".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_and_mail_links_go_to_the_system_with_a_lowercase_scheme() {
        for (url, expected) in [
            ("https://example.com/a?t=AbC", "https://example.com/a?t=AbC"),
            ("HTTP://Example.com", "http://Example.com"),
            ("MailTo:a@example.com", "mailto:a@example.com"),
        ] {
            assert_eq!(system_url(url).as_deref(), Some(expected));
        }
    }

    #[test]
    fn other_links_are_refused() {
        for url in [
            "",
            "example.com",
            "file:///sdcard/a",
            "content://provider/a",
            "intent://x#Intent;end",
            "javascript:alert(1)",
            "tel:123",
            "httpss://example.com",
            " https://example.com",
        ] {
            assert_eq!(system_url(url), None, "{url:?}");
        }
    }
}
