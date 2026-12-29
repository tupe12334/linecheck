//! Turns every coded error into its printed text.
#[rustfmt::skip]
mod codes;
#[cfg(test)]
mod codes_tests;
mod plain;
use std::fmt;

/// The parts of a coded error. Its [`Display`](fmt::Display) is the one layout of every coded error.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Message {
    /// The error code, such as `LC001`.
    pub code: &'static str,
    /// What failed, with the path when there is one.
    pub heading: String,
    /// The cause in plain words, when one is known.
    pub problem: Option<String>,
    /// What to do about it.
    pub fix: String,
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "error[{}]: {}", self.code, self.heading)?;
        if let Some(problem) = &self.problem {
            write!(f, "\n  problem: {problem}")?;
        }
        write!(f, "\n  fix: {}", self.fix)
    }
}
