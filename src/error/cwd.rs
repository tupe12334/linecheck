use std::fmt;
use std::io;

/// The current directory could not be read.
#[derive(Debug)]
pub struct CwdError(pub io::Error);

impl fmt::Display for CwdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "error[LC005]: cannot read the current directory\n  problem: {}\n  fix: run linecheck from a directory that exists",
            self.0
        )
    }
}

impl std::error::Error for CwdError {}
