use std::io;
use std::path::PathBuf;

/// A file that could not be read for checking.
#[derive(Debug)]
pub struct ReadError {
    /// The file.
    pub path: PathBuf,
    /// The underlying I/O error.
    pub source: io::Error,
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
