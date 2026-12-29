//! Core file-checking logic: resolves limits and returns a [`FileResult`].
mod build;
mod options;
mod resolve;
use crate::config::Config;
use crate::error::ReadError;
use crate::lines::{content_info, file_info, read_info};
use crate::result::FileResult;
use anyhow::Result;
use build::build_result;
pub use options::CheckOptions;
use std::path::Path;

/// Check a single file; pass `None` for `config` to fall back to the thresholds in `opts`.
pub fn check_file(path: &Path, config: Option<&Config>, opts: &CheckOptions) -> Result<FileResult> {
    let (lines, ignored) = file_info(path)?;
    Ok(build_result(path, lines, ignored, config, opts))
}

/// Like [`check_file`], but a file that cannot be read gives a typed [`ReadError`].
pub fn try_check_file(
    path: &Path,
    config: Option<&Config>,
    opts: &CheckOptions,
) -> Result<FileResult, ReadError> {
    let (lines, ignored) = read_info(path).map_err(|source| ReadError {
        path: path.into(),
        source,
    })?;
    Ok(build_result(path, lines, ignored, config, opts))
}

/// Check in-memory content against the rule matching `path`, with no filesystem access.
///
/// `path` is used only for glob-pattern matching — it does not need to exist on disk.
/// The entry point for hosts that supply content, not a file, such as the WASM bindings.
#[must_use]
pub fn check_content(
    path: &Path,
    content: &[u8],
    config: Option<&Config>,
    opts: &CheckOptions,
) -> FileResult {
    let (lines, ignored) = content_info(content);
    build_result(path, lines, ignored, config, opts)
}

#[cfg(test)]
#[path = "../checker_tests.rs"]
mod tests;
