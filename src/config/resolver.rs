use super::{Config, ConfigError, try_load_config};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Resolves per-file configs by walking up the directory tree, caching results.
pub struct ConfigResolver {
    explicit: Option<PathBuf>,
    config_name: String,
    cache: HashMap<PathBuf, Config>,
}

impl ConfigResolver {
    /// Create a resolver: `Some(path)` pins one config, `None` enables hierarchical lookup.
    #[must_use]
    pub fn new(explicit: Option<PathBuf>, config_name: &str) -> Self {
        Self {
            explicit,
            config_name: config_name.to_owned(),
            cache: HashMap::new(),
        }
    }
    /// Returns the config for `file`, or `None`. An invalid config is reported on stderr and treated as absent.
    pub fn resolve(&mut self, file: &Path) -> Option<Config> {
        self.try_resolve(file)
            .inspect_err(|e| eprintln!("{e}"))
            .ok()
            .flatten()
    }
    /// Like [`resolve`](Self::resolve), but returns the error for an invalid config.
    pub fn try_resolve(&mut self, file: &Path) -> Result<Option<Config>, ConfigError> {
        let path = self.explicit.clone().or_else(|| {
            file.parent()?
                .ancestors()
                .map(|a| a.join(&self.config_name))
                .find(|c| c.exists())
        });
        path.map_or(Ok(None), |p| self.load_cached(p))
    }
    fn load_cached(&mut self, path: PathBuf) -> Result<Option<Config>, ConfigError> {
        if let Some(cfg) = self.cache.get(&path) {
            return Ok(Some(cfg.clone()));
        }
        if !path.exists() {
            return Err(ConfigError::NotFound { path });
        }
        let cfg = try_load_config(&path)?;
        self.cache.insert(path, cfg.clone());
        Ok(Some(cfg))
    }
}
