use std::fmt;
use std::path::PathBuf;

/// A path argument that does not exist.
#[derive(Debug)]
pub struct PathError {
    /// The missing path.
    pub path: PathBuf,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "error[LC004]: path not found: {}\n  fix: check the path argument, or remove it",
            self.path.display()
        )
    }
}

impl std::error::Error for PathError {}
