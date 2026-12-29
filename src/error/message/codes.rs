//! The one mapping from each error to its code, heading, problem and fix: one line per case.
use super::Message;
use super::plain::{plain_io, plain_parse};
use crate::error::{ConfigError, CwdError, PathError, ReadError, WalkError};
use std::fmt;

/// `(code, heading, problem, fix)` of one error.
type Parts = (&'static str, String, Option<String>, &'static str);

fn config(e: &ConfigError) -> Parts {
    match e {
        ConfigError::Parse { path: None, message } => ("LC001", "invalid config".into(), Some(plain_parse(message)), "correct the config as the problem above describes"),
        ConfigError::Parse { path: Some(p), message } => ("LC001", format!("invalid config file {}", p.display()), Some(plain_parse(message)), "correct the config as the problem above describes, then rerun"),
        ConfigError::Read { path, source } => ("LC002", format!("cannot read config file {}", path.display()), Some(plain_io(source)), "make the file readable, or remove it, then rerun"),
        ConfigError::NotFound { path } => ("LC003", format!("config file not found: {}", path.display()), None, "check the --config path, or leave out --config to use linecheck.yml from the project"),
    }
}

fn path(e: &PathError) -> Parts { ("LC004", format!("path not found: {}", e.path.display()), None, "check the path argument, or remove it") }

fn cwd(e: &CwdError) -> Parts { ("LC005", "cannot read the current directory".into(), Some(plain_io(&e.0)), "run linecheck from a directory that exists") }

fn read(e: &ReadError) -> Parts { ("LC006", format!("cannot read file {}", e.path.display()), Some(plain_io(&e.source)), "make the file readable, or exclude it, then rerun") }

fn walk(e: &WalkError) -> Parts {
    let dir = e.source.path().map_or("(unknown)".into(), |p| p.display().to_string());
    let problem = e.source.io_error().map_or(e.source.to_string(), plain_io);
    ("LC007", format!("cannot read directory {dir}"), Some(problem), "make the directory readable, or exclude it, then rerun")
}

macro_rules! coded {
    ($($ty:ty => $parts:ident),*) => {$(
        impl $ty {
            /// The code, heading, problem and fix of this error.
            #[must_use]
            pub fn message(&self) -> Message {
                let (code, heading, problem, fix) = $parts(self);
                Message { code, heading, problem, fix: fix.to_owned() }
            }
        }
        impl fmt::Display for $ty {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { self.message().fmt(f) }
        }
    )*};
}

coded!(ConfigError => config, PathError => path, CwdError => cwd, ReadError => read, WalkError => walk);
