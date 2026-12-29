use std::path::PathBuf;

/// A path argument that does not exist.
#[derive(Debug)]
pub struct PathError {
    /// The missing path.
    pub path: PathBuf,
}

impl std::error::Error for PathError {}
