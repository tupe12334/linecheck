use std::io;

/// The current directory could not be read.
#[derive(Debug)]
pub struct CwdError(pub io::Error);

impl std::error::Error for CwdError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}
