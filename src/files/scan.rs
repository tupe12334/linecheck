use super::filters::{excluded, hidden};
use glob::Pattern;
use std::path::PathBuf;
use walkdir::WalkDir;

/// Like [`collect_files`](super::collect_files), but also reports failures.
///
/// Returns `(files, failed)`: `failed` is true if a directory could not be traversed
/// or a path does not exist.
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
            eprintln!(
                "error[LC004]: path not found: {}\n  fix: check the path argument, or remove it",
                path.display()
            );
            failed = true;
        }
    }
    (files, failed)
}
