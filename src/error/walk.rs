/// A directory that could not be traversed.
#[derive(Debug)]
pub struct WalkError {
    /// The traversal failure; it names the directory.
    pub source: walkdir::Error,
}

impl std::error::Error for WalkError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}
