//! Reads one file for checking.
use crate::error::ReadError;
use crate::lines::content_info;
use std::fs;
use std::path::Path;

/// Like [`crate::lines::file_info`], with the typed error.
pub(crate) fn read_info(path: &Path) -> Result<(usize, bool), ReadError> {
    fs::read(path)
        .map(|data| content_info(&data))
        .map_err(|source| ReadError {
            path: path.into(),
            source,
        })
}
