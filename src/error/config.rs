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
    /// The text is not a valid config: bad YAML, a wrong type, a missing field or an unknown key.
    Parse {
        /// The config file, or `None` for in-memory text.
        path: Option<PathBuf>,
        /// The parser's description, including line and column.
        message: String,
    },
    /// An explicitly requested config file does not exist.
    NotFound {
        /// The config file.
        path: PathBuf,
    },
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            _ => None,
        }
    }
}
