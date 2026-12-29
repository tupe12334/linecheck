//! Every coded error that stops a run: code, problem and fix (`LC001`–`LC005`).
mod config;
mod config_display;
mod cwd;
mod path;
pub use config::ConfigError;
pub use cwd::CwdError;
pub use path::PathError;
