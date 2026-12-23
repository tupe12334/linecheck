//! Errors raised when a `linecheck.yml` exists but cannot be used.
use std::fmt;
use std::io;
use std::path::PathBuf;

/// Why a `linecheck.yml` could not be used.
#[derive(Debug)]
pub enum ConfigError {
    /// The file exists but could not be read.
    Read {
        /// The config file.
        path: PathBuf,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// The file is not a valid config: bad YAML, a wrong type, or an unknown key.
    Parse {
        /// The config file.
        path: PathBuf,
        /// The parser's description, including line and column.
        message: String,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (code, path, problem, fix) = match self {
            Self::Read { path, source } => (
                "LC002",
                path,
                source.to_string(),
                "make the file readable, or remove it",
            ),
            Self::Parse { path, message } => (
                "LC001",
                path,
                message.clone(),
                "correct the YAML, or remove the unknown key (valid keys: rules, exclude)",
            ),
        };
        write!(
            f,
            "error[{code}]: invalid config file {}\n  problem: {problem}\n  fix: {fix}, then rerun",
            path.display()
        )
    }
}

impl std::error::Error for ConfigError {}
