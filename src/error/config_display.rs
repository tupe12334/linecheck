use super::ConfigError;
use super::plain::{plain_io, plain_parse};
use std::fmt;

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (code, what, path, problem, fix) = match self {
            Self::Read { path, source } => (
                "LC002",
                "cannot read config file",
                path,
                plain_io(source),
                "make the file readable, or remove it",
            ),
            Self::Parse { path, message } => (
                "LC001",
                "invalid config file",
                path,
                plain_parse(message),
                "correct the YAML, or remove the unknown key named above",
            ),
            Self::NotFound { path } => {
                return write!(
                    f,
                    "error[LC003]: config file not found: {}\n  fix: check the --config path, or leave out --config to use linecheck.yml from the project",
                    path.display()
                );
            }
        };
        write!(
            f,
            "error[{code}]: {what} {}\n  problem: {problem}\n  fix: {fix}, then rerun",
            path.display()
        )
    }
}
