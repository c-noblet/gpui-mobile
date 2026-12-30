// Modified by gpui-pocket (c-noblet/gpui-pocket).

//! File selector for picking files and directories.
//!
//! Provides a cross-platform file picker API backed by:
//! - iOS: `UIDocumentPickerViewController` via Objective-C
//! - Android: Storage Access Framework via JNI
//!
//! Inspired by [file_selector](https://pub.dev/packages/file_selector).
//!
//! Feature-gated behind `file_selector`.

#[cfg(target_os = "android")]
mod android;
mod error;
#[cfg(target_os = "ios")]
mod ios;
#[cfg(any(target_os = "android", test))]
mod pending;

#[cfg(target_os = "android")]
pub(crate) use android::save as recovery;
pub use error::FileError;

#[cfg(not(any(target_os = "ios", target_os = "android")))]
const UNAVAILABLE: &str = "file_selector is only available on iOS and Android";

/// A group of file type filters.
///
/// At least one of `extensions`, `mime_types`, or `utis` should be non-empty.
#[derive(Debug, Clone, Default)]
pub struct TypeGroup {
    /// Human-readable label for this group (e.g. "Images").
    pub label: String,
    /// File extensions without the dot (e.g. `["jpg", "png"]`).
    pub extensions: Vec<String>,
    /// MIME types (e.g. `["image/jpeg", "image/png"]`).
    pub mime_types: Vec<String>,
    /// iOS Uniform Type Identifiers (e.g. `["public.jpeg", "public.png"]`).
    /// If empty, `extensions` and `mime_types` are used to infer UTIs.
    pub utis: Vec<String>,
}

/// Options for opening a file.
#[derive(Debug, Clone, Default)]
pub struct OpenFileOptions {
    /// Accepted file type groups. Empty means all files.
    pub accept_type_groups: Vec<TypeGroup>,
    /// Initial directory to open the picker in (platform hint, may be ignored).
    pub initial_directory: Option<String>,
    /// The most a file may hold. A larger one fails the call with
    /// [`FileError::TooLarge`], and [`open_files`] then keeps no file at all. GPUI's own
    /// `prompt_for_paths` has no limit.
    pub max_bytes: Option<u64>,
}

/// Options for getting a save path.
#[derive(Debug, Clone, Default)]
pub struct SaveFileOptions {
    /// Accepted file type groups.
    pub accept_type_groups: Vec<TypeGroup>,
    /// Initial directory (platform hint).
    pub initial_directory: Option<String>,
    /// Suggested file name.
    pub suggested_name: Option<String>,
}

/// A file selected by the user.
#[derive(Debug, Clone)]
pub struct SelectedFile {
    /// Absolute path of the file: on Android and iOS, a copy the app owns.
    pub path: String,
    /// Display name of the file.
    pub name: String,
}

/// A document that was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedFile {
    /// The name of the document the user chose, which may differ from the one suggested.
    pub name: String,
    /// Its `content://` address on Android, its path on iOS. The app keeps no grant on it.
    pub address: String,
}

/// A save finished after the process that asked for it was gone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecoveredSave {
    /// [`SaveFileOptions::suggested_name`] of the call.
    pub suggested_name: String,
    /// What was written, or why nothing was.
    pub outcome: Result<SavedFile, String>,
}

/// Asks the user where to save `bytes`, and writes them there.
///
/// Returns `Ok(None)` if the user cancelled. No lasting grant on the document is kept.
///
/// On Android the save survives the death of the app's process while the picker is
/// open: the bytes wait in a private file, the restored request Activity writes them,
/// and this call, gone with the process, is answered by [`take_recovered_saves`].
/// When a write fails, a document that held no byte before is deleted. iOS has no
/// such recovery.
pub fn save_file(options: &SaveFileOptions, bytes: &[u8]) -> Result<Option<SavedFile>, FileError> {
    #[cfg(target_os = "ios")]
    {
        ios::save_file(options, bytes).map_err(FileError::from)
    }
    #[cfg(target_os = "android")]
    {
        android::save::save_file(options, bytes).map_err(FileError::from)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = (options, bytes);
        Err(UNAVAILABLE.into())
    }
}

/// The saves finished for an earlier process, each given once. Empty on iOS.
///
/// Ask at start, and again when the window becomes active: the request Activity that
/// finishes a save stays in front until it is done.
pub fn take_recovered_saves() -> Result<Vec<RecoveredSave>, FileError> {
    #[cfg(target_os = "android")]
    {
        android::save::take_recovered_saves().map_err(FileError::from)
    }
    #[cfg(not(target_os = "android"))]
    {
        Ok(Vec::new())
    }
}

/// Whether, since the last call, Android restored a request whose caller died with its
/// process: an [`open_file`], a directory pick or another call that waited, permission
/// and image requests included. Its answer is dropped, so the app asks again. Saves are
/// reported by [`take_recovered_saves`] instead. Always `false` on iOS.
pub fn take_lost_request() -> bool {
    #[cfg(target_os = "android")]
    {
        crate::android::request::take_lost()
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Open a file picker to select a single file.
///
/// Returns `Ok(None)` if the user cancelled. It waits for the user, so on Android it
/// is an error on GPUI's and the UI thread, like the other calls here.
///
/// Like every call here but [`save_file`], it does not survive the death of the
/// process while the picker is open; [`take_lost_request`] then says so.
pub fn open_file(options: &OpenFileOptions) -> Result<Option<SelectedFile>, FileError> {
    #[cfg(target_os = "ios")]
    {
        ios::open_file(options)
    }
    #[cfg(target_os = "android")]
    {
        android::open_file(options)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = options;
        Err(UNAVAILABLE.into())
    }
}

/// Open a file picker to select multiple files.
///
/// Returns an empty Vec if the user cancelled.
pub fn open_files(options: &OpenFileOptions) -> Result<Vec<SelectedFile>, FileError> {
    #[cfg(target_os = "ios")]
    {
        ios::open_files(options)
    }
    #[cfg(target_os = "android")]
    {
        android::open_files(options)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = options;
        Err(UNAVAILABLE.into())
    }
}

/// Open a save dialog to get a file path from the user.
///
/// On Android this and [`get_directory_path`] give a `content://` address, with a
/// grant the app keeps; write to it through `ContentResolver`.
///
/// Returns `Ok(None)` if the user cancelled.
///
/// To write a file, use [`save_file`]. This call cannot survive the death of the
/// process: the empty document the picker created is then deleted and
/// [`take_recovered_saves`] reports the failure. A provider that gives no lasting
/// grant still answers the address, which the app can then not write to.
pub fn get_save_path(options: &SaveFileOptions) -> Result<Option<String>, FileError> {
    #[cfg(target_os = "ios")]
    {
        ios::get_save_path(options).map_err(FileError::from)
    }
    #[cfg(target_os = "android")]
    {
        android::get_save_path(options).map_err(FileError::from)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = options;
        Err(UNAVAILABLE.into())
    }
}

/// Open a directory picker.
///
/// Returns `Ok(None)` if the user cancelled.
pub fn get_directory_path(initial_directory: Option<&str>) -> Result<Option<String>, FileError> {
    #[cfg(target_os = "ios")]
    {
        ios::get_directory_path(initial_directory).map_err(FileError::from)
    }
    #[cfg(target_os = "android")]
    {
        android::get_directory_path(initial_directory).map_err(FileError::from)
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        let _ = initial_directory;
        Err(UNAVAILABLE.into())
    }
}
