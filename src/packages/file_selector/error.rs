//! Why a call of the file selector failed.

/// The error of every call of the file selector.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileError {
    /// The document called `name` holds more than [`max_bytes`](super::OpenFileOptions::max_bytes).
    TooLarge {
        /// The display name of the document.
        name: String,
        /// The limit it is over.
        max_bytes: u64,
    },
    /// Anything else.
    Other(String),
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLarge { name, max_bytes } => {
                write!(f, "{name} is larger than the limit of {max_bytes} bytes")
            }
            Self::Other(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for FileError {}

impl From<String> for FileError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}

impl From<&str> for FileError {
    fn from(message: &str) -> Self {
        Self::Other(message.into())
    }
}

/// So that `?` still works where errors are strings.
impl From<FileError> for String {
    fn from(error: FileError) -> Self {
        error.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::FileError;

    #[test]
    fn the_text_names_the_document_and_the_limit() {
        let error = FileError::TooLarge {
            name: "a.bin".into(),
            max_bytes: 4,
        };
        assert_eq!(
            String::from(error),
            "a.bin is larger than the limit of 4 bytes"
        );
        assert_eq!(FileError::from("disk full").to_string(), "disk full");
    }
}
