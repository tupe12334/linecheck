//! Low-level line counting and inline-ignore detection.
use crate::checker::read_info;
use anyhow::Result;
use std::path::Path;

// Escape ':' as \x3a so this file does not contain the marker as a raw literal
// and accidentally ignore itself when linecheck scans its own source tree.
const IGNORE_MARKER: &[u8] = b"linecheck\x3aignore";

/// Read `path` and return `(line_count, is_ignored)`.
///
/// `is_ignored` is `true` when the file contains the ignore marker anywhere.
///
/// An unreadable file gives a [`crate::ReadError`]; get it with `downcast_ref`.
pub fn file_info(path: &Path) -> Result<(usize, bool)> {
    Ok(read_info(path)?)
}

/// Compute `(line_count, is_ignored)` directly from in-memory bytes (used by
/// WASM bindings). Binary content is treated as ignored — its raw newline
/// bytes aren't meaningful lines.
#[must_use]
pub fn content_info(data: &[u8]) -> (usize, bool) {
    let ignored = content_inspector::inspect(data).is_binary()
        || data
            .windows(IGNORE_MARKER.len())
            .any(|w| w == IGNORE_MARKER);
    (count_newlines(data), ignored)
}

/// Count logical lines in raw file bytes.
///
/// A file with no trailing newline has its last line counted anyway, so
/// `"hello\nworld"` returns 2 just like `"hello\nworld\n"`.
#[must_use]
pub fn count_newlines(data: &[u8]) -> usize {
    if data.is_empty() {
        return 0;
    }
    let newlines = data.iter().filter(|&&b| b == b'\n').count();
    newlines + usize::from(data.last() != Some(&b'\n'))
}

#[cfg(test)]
#[path = "lines_tests.rs"]
mod tests;
