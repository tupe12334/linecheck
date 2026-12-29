use super::{Config, ConfigError, try_load_config};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The configs already loaded and the errors already printed.
#[derive(Default)]
pub(super) struct Cache {
    configs: HashMap<PathBuf, Config>,
    reported: HashSet<String>,
}

impl Cache {
    pub(super) fn load(&mut self, path: PathBuf) -> Result<Option<Config>, ConfigError> {
        if let Some(cfg) = self.configs.get(&path) {
            return Ok(Some(cfg.clone()));
        }
        if !path.exists() {
            return Err(ConfigError::NotFound { path });
        }
        let cfg = try_load_config(&path)?;
        self.configs.insert(path, cfg.clone());
        Ok(Some(cfg))
    }

    pub(super) fn print_once(&mut self, error: &ConfigError) {
        let message = error.to_string();
        if !self.reported.contains(&message) {
            eprintln!("{message}");
            self.reported.insert(message);
        }
    }
}
