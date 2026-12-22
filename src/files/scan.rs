use super::filters::excluded;
use glob::Pattern;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Like [`collect_files`](super::collect_files), but also reports failures.
///
/// Returns `(files, failed)`: `failed` is true if a directory could not be traversed.
#[must_use]
pub fn scan_files(paths: &[PathBuf], exclude: &[String]) -> (Vec<PathBuf>, bool) {
    let pats: Vec<Pattern> = exclude
        .iter()
        .filter_map(|p| Pattern::new(p).ok())
        .collect();
    let mut files = Vec::new();
    let mut failed = false;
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
                    Err(err) => {
                        eprintln!("Error: {err}");
                        failed = true;
                    }
                }
            }
        } else {
            eprintln!("Warning: path not found: {}", path.display());
        }
    }
    (files, failed)
}

fn hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|s| s.starts_with('.') && s.len() > 1)
}
