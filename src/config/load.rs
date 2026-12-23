use super::{Config, ConfigError, warn_invalid_patterns};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// Load a `linecheck.yml` from `path`.
///
/// A missing file yields [`Config::default`]. A file that exists but cannot be
/// read, is not valid YAML, or contains an unknown key is an error.
///
/// # Errors
///
/// Returns [`ConfigError`] when the file exists but cannot be read or parsed.
pub fn load_config(path: &Path) -> Result<Config, ConfigError> {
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
        path: path.to_path_buf(),
        message: e.to_string(),
    })?;
    warn_invalid_patterns(&cfg, path);
    Ok(cfg)
}
