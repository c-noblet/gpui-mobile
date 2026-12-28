// Modified by the shared fork (c-noblet/gpui-mobile).

//! Key-value persistent storage (NSUserDefaults / SharedPreferences).

#[cfg(target_os = "android")]
mod android;
#[cfg(target_os = "ios")]
mod ios;

/// Cross-platform key-value persistent storage.
///
/// On iOS this wraps `NSUserDefaults.standardUserDefaults`.
/// On Android this wraps `PreferenceManager.getDefaultSharedPreferences()`.
pub struct SharedPreferences {
    #[cfg(target_os = "ios")]
    inner: ios::IosSharedPreferences,
    #[cfg(target_os = "android")]
    inner: android::AndroidSharedPreferences,
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    #[allow(dead_code, reason = "baseline")]
    inner: (),
}

impl SharedPreferences {
    /// Get the default shared preferences instance.
    pub fn instance() -> Self {
        #[cfg(target_os = "ios")]
        {
            Self {
                inner: ios::IosSharedPreferences::new(),
            }
        }
        #[cfg(target_os = "android")]
        {
            Self {
                inner: android::AndroidSharedPreferences::new(),
            }
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            Self { inner: () }
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn get_string(&self, key: &str) -> Option<String> {
        #[cfg(target_os = "ios")]
        {
            self.inner.get_string(key)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.get_string(key)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = key;
            None
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn set_string(&self, key: &str, value: &str) -> Result<(), String> {
        #[cfg(target_os = "ios")]
        {
            self.inner.set_string(key, value)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.set_string(key, value)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = (key, value);
            Err("Not supported".into())
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn get_int(&self, key: &str) -> Option<i64> {
        #[cfg(target_os = "ios")]
        {
            self.inner.get_int(key)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.get_int(key)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = key;
            None
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn set_int(&self, key: &str, value: i64) -> Result<(), String> {
        #[cfg(target_os = "ios")]
        {
            self.inner.set_int(key, value)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.set_int(key, value)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = (key, value);
            Err("Not supported".into())
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        #[cfg(target_os = "ios")]
        {
            self.inner.get_bool(key)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.get_bool(key)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = key;
            None
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn set_bool(&self, key: &str, value: bool) -> Result<(), String> {
        #[cfg(target_os = "ios")]
        {
            self.inner.set_bool(key, value)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.set_bool(key, value)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = (key, value);
            Err("Not supported".into())
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn remove(&self, key: &str) -> Result<(), String> {
        #[cfg(target_os = "ios")]
        {
            self.inner.remove(key)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.remove(key)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = key;
            Err("Not supported".into())
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn clear(&self) -> Result<(), String> {
        #[cfg(target_os = "ios")]
        {
            self.inner.clear()
        }
        #[cfg(target_os = "android")]
        {
            self.inner.clear()
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            Err("Not supported".into())
        }
    }

    #[expect(missing_docs, reason = "baseline")]
    pub fn contains_key(&self, key: &str) -> bool {
        #[cfg(target_os = "ios")]
        {
            self.inner.contains_key(key)
        }
        #[cfg(target_os = "android")]
        {
            self.inner.contains_key(key)
        }
        #[cfg(not(any(target_os = "ios", target_os = "android")))]
        {
            let _ = key;
            false
        }
    }
}
