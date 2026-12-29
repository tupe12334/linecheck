use linecheck::{
    checker::{CheckOptions, check_file},
    config::ConfigResolver,
    error::ReadError,
    result::FileResult,
};
use std::path::{Path, PathBuf};

/// Check one file, reporting a failure on stderr.
fn check(f: &Path, resolver: &mut ConfigResolver, opts: &CheckOptions) -> Option<FileResult> {
    let cfg = resolver.try_resolve(f).inspect_err(|e| eprintln!("{e}"));
    check_file(f, cfg.ok()?.as_ref(), opts)
        .map_err(|source| ReadError {
            path: f.to_path_buf(),
            source,
        })
        .inspect_err(|e| eprintln!("{e}"))
        .ok()
}

/// Run `each` on every readable file; returns `true` if any file could not be checked.
pub(crate) fn run<F: FnMut(&PathBuf, FileResult)>(
    files: &[PathBuf],
    resolver: &mut ConfigResolver,
    opts: &CheckOptions,
    mut each: F,
) -> bool {
    let mut read_failed = false;
    for f in files {
        match check(f, resolver, opts) {
            Some(r) => each(f, r),
            None => read_failed = true,
        }
    }
    read_failed
}
