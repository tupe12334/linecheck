use super::{Config, ConfigError, warn_invalid_patterns};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Load a `linecheck.yml` from `path`. Reports an unusable file on stderr and returns
/// [`Config::default`]; use [`try_load_config`] to get the error instead.
#[must_use]
pub fn load_config(path: &Path) -> Config {
    try_load_config(path).unwrap_or_else(|e| {
        eprintln!("{e}");
        Config::default()
    })
}

/// Like [`load_config`], but returns the error for an unusable file.
///
/// A missing file yields [`Config::default`]. A file that exists but cannot be
/// read, is not valid YAML, or contains an unknown key is an error.
///
/// # Errors
///
/// Returns [`ConfigError`] when the file exists but cannot be read or parsed.
pub fn try_load_config(path: &Path) -> Result<Config, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Config::default()),
        Err(source) => {
            return Err(ConfigError::Read {
                path: path.to_path_buf(),
                source,
            });
        }
    };
    let cfg: Config = serde_yaml::from_str(&text).map_err(|e| ConfigError::Parse {
        path: Some(path.to_path_buf()),
        message: e.to_string(),
    })?;
    warn_invalid_patterns(&cfg, path);
    Ok(cfg)
}
