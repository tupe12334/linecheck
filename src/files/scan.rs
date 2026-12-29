use super::filters::{excluded, hidden};
use crate::error::{PathError, WalkError};
use glob::Pattern;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Like [`collect_files`](super::collect_files), but also reports failures.
///
/// Returns `(files, missing, failed)`: `missing` holds the paths that do not exist,
/// and `failed` holds the directories that could not be traversed.
#[must_use]
pub fn scan_files(
    paths: &[PathBuf],
    exclude: &[String],
) -> (Vec<PathBuf>, Vec<PathError>, Vec<WalkError>) {
    let pats: Vec<Pattern> = exclude
        .iter()
        .filter_map(|p| Pattern::new(p).ok())
        .collect();
    let mut files = Vec::new();
    let mut missing = Vec::new();
    let mut failed = Vec::new();
    for path in paths {
        if path.is_file() {
            if !excluded(path, None, &pats) {
                files.push(path.clone());
            }
        } else if path.is_dir() {
            for entry in WalkDir::new(path)
                .follow_links(false)
                .into_iter()
                .filter_entry(|e| {
                    (e.depth() == 0 || !hidden(e.path())) && !excluded(e.path(), Some(path), &pats)
                })
            {
                match entry {
                    Ok(e) if e.file_type().is_file() => files.push(e.into_path()),
                    Ok(_) => {}
                    Err(e) => failed.push(WalkError {
                        problem: e.to_string(),
                    }),
                }
            }
        } else {
            missing.push(PathError { path: path.clone() });
        }
    }
    (files, missing, failed)
}
