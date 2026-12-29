//! File collection: walks paths and applies exclude patterns.
mod filters;
mod scan;
pub use scan::scan_files;
use std::path::PathBuf;

/// Collect all files reachable from `paths`, skipping excluded or hidden paths.
#[must_use]
pub fn collect_files(paths: &[PathBuf], exclude: &[String]) -> Vec<PathBuf> {
    let (files, missing, failed) = scan_files(paths, exclude);
    for e in &missing {
        eprintln!("{e}");
    }
    for e in &failed {
        eprintln!("{e}");
    }
    files
}

#[cfg(test)]
#[path = "../files_tests.rs"]
mod tests;
