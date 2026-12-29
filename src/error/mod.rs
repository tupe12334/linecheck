//! Every coded error that stops or fails a run: code, problem and fix (`LC001`–`LC007`).
//!
//! The CLI prints them in `src/fatal.rs` (errors that stop the run), `src/main.rs`
//! (missing and unreadable paths) and `src/display/run.rs` (per-file failures).
//! The library prints them only in the calls that return no error: `load_config`,
//! `ConfigResolver::resolve` and `collect_files`.
mod config;
mod config_display;
mod cwd;
mod path;
mod plain;
mod read;
mod walk;
pub use config::ConfigError;
pub use cwd::CwdError;
pub use path::PathError;
pub use read::ReadError;
pub use walk::WalkError;
