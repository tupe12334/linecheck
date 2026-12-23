use crate::glob_path::glob_path;
use glob::Pattern;
use std::path::Path;

pub(super) fn hidden(path: &Path) -> bool {
    path.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|s| s.starts_with('.') && s.len() > 1)
}

pub(super) fn excluded(path: &Path, root: Option<&Path>, pats: &[Pattern]) -> bool {
    if let Some(rel) = root.and_then(|r| path.strip_prefix(r).ok()) {
        let s = glob_path(rel);
        if pats.iter().any(|p| p.matches(&s)) {
            return true;
        }
    }
    let s = glob_path(path);
    let n = s.strip_prefix("./").unwrap_or(&s);
    pats.iter().any(|p| p.matches(n) || p.matches(&s))
}
