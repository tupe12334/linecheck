use super::cache::Cache;
use super::{Config, ConfigError};
use std::path::{Path, PathBuf};

/// Resolves per-file configs by walking up the directory tree, caching results.
pub struct ConfigResolver {
    explicit: Option<PathBuf>,
    config_name: String,
    cache: Cache,
}

impl ConfigResolver {
    /// Create a resolver: `Some(path)` pins one config, `None` enables hierarchical lookup.
    #[must_use]
    pub fn new(explicit: Option<PathBuf>, config_name: &str) -> Self {
        Self {
            explicit,
            config_name: config_name.to_owned(),
            cache: Cache::default(),
        }
    }
    /// Returns the config for `file`, or `None`. An invalid config is reported once on stderr and treated as absent.
    pub fn resolve(&mut self, file: &Path) -> Option<Config> {
        self.try_resolve(file).unwrap_or_else(|e| {
            self.cache.print_once(&e);
            None
        })
    }
    /// Like [`resolve`](Self::resolve), but returns the error for an invalid config.
    pub fn try_resolve(&mut self, file: &Path) -> Result<Option<Config>, ConfigError> {
        let path = self.explicit.clone().or_else(|| {
            file.parent()?
                .ancestors()
                .map(|a| a.join(&self.config_name))
                .find(|c| c.exists())
        });
        path.map_or(Ok(None), |p| self.cache.load(p))
    }
}
