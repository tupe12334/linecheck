//! Every coded error that stops or fails a run (`LC001`–`LC007`).
//!
//! `message/codes.rs` holds the one mapping from each error to its code, problem
//! and fix, and [`Message`] formats every one of them.
//!
//! Places that print these errors, or hand them to a host:
//! - `src/fatal.rs`: errors that stop the CLI run.
//! - `src/files/mod.rs` (`print_scan_errors`): missing paths and unreadable
//!   directories, for `src/main.rs`, `scan_files` and `collect_files`.
//! - `src/display/run.rs`: per-file config and read failures.
//! - `src/config/load.rs` (`load_config`) and `src/config/cache.rs`
//!   (`ConfigResolver::resolve`): config errors in calls that return no error.
//! - `crates/wasm/src/js_error.rs`: a config error as a JS `Error` with `code`, `problem`, `fix`.
//! - `crates/wasm-wasi/src/check.rs`: a config error as `code`, `problem`, `fix` in the JSON result.
//! - `src/config/validate.rs` prints an uncoded invalid-pattern warning (issue #75).
mod config;
mod cwd;
mod message;
mod path;
mod read;
mod walk;
pub use config::ConfigError;
pub use cwd::CwdError;
pub use message::Message;
pub use path::PathError;
pub use read::ReadError;
pub use walk::WalkError;
