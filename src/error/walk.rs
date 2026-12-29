use std::fmt;

/// A directory that could not be traversed.
#[derive(Debug)]
pub struct WalkError {
    /// The traversal failure, including the directory.
    pub problem: String,
}

impl fmt::Display for WalkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "error[LC007]: cannot read a directory\n  problem: {}\n  fix: make the directory readable, or exclude it, then rerun",
            self.problem
        )
    }
}

impl std::error::Error for WalkError {}
