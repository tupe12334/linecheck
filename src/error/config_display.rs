use super::ConfigError;
use std::fmt;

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
            "error[{code}]: invalid config file {}\n  problem: {problem}\n  fix: {fix}, then rerun",
            path.display()
        )
    }
}
