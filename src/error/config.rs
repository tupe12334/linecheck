use std::io;
use std::path::PathBuf;

/// Why a config file could not be used.
#[derive(Debug)]
#[non_exhaustive]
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
    /// An explicitly requested config file does not exist.
    NotFound {
        /// The config file.
        path: PathBuf,
    },
}

impl std::error::Error for ConfigError {}
