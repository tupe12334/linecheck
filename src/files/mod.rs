//! File collection: walks paths and applies exclude patterns.
mod filters;
mod scan;
use crate::error::{PathError, WalkError};
pub use scan::scan_files_detailed;
use std::path::PathBuf;

/// Collect all files reachable from `paths`, skipping excluded or hidden paths.
#[must_use]
pub fn collect_files(paths: &[PathBuf], exclude: &[String]) -> Vec<PathBuf> {
    scan_files(paths, exclude).0
}

/// Like [`collect_files`], but also reports failures.
///
/// Returns `(files, failed)`: `failed` is true if a directory could not be traversed.
/// Missing paths and traversal failures are printed on stderr.
#[must_use]
pub fn scan_files(paths: &[PathBuf], exclude: &[String]) -> (Vec<PathBuf>, bool) {
    let (files, missing, failed) = scan_files_detailed(paths, exclude);
    print_scan_errors(&missing, &failed);
    (files, !failed.is_empty())
}

/// Print missing paths and traversal failures on stderr, one coded error each.
pub fn print_scan_errors(missing: &[PathError], failed: &[WalkError]) {
    for e in missing {
        eprintln!("{e}");
    }
    for e in failed {
        eprintln!("{e}");
    }
}

#[cfg(test)]
#[path = "../files_tests.rs"]
mod tests;
