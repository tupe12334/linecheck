use std::fmt;
use std::path::PathBuf;

/// A file that could not be read for checking.
#[derive(Debug)]
pub struct ReadError {
    /// The file.
    pub path: PathBuf,
    /// The underlying failure.
    pub source: anyhow::Error,
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "error[LC006]: cannot read file {}\n  problem: {}\n  fix: make the file readable, or exclude it, then rerun",
            self.path.display(),
            self.source.root_cause()
        )
    }
}

impl std::error::Error for ReadError {}
