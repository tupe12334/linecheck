//! YAML configuration loading and hierarchical config resolution.
mod cache;
mod load;
mod parse;
mod resolver;
mod validate;
pub use crate::error::ConfigError;
use crate::rule::Rule;
pub use load::{load_config, try_load_config};
pub use parse::parse_config;
pub use resolver::ConfigResolver;
use serde::Deserialize;
pub(crate) use validate::warn_invalid_patterns;

/// A parsed `linecheck.yml` configuration file.
#[derive(Debug, Deserialize, Default, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Ordered list of glob rules. The first matching rule wins.
    #[serde(default)]
    pub rules: Vec<Rule>,
    /// Glob patterns for files and directories to skip entirely.
    #[serde(default)]
    pub exclude: Vec<String>,
}

#[cfg(test)]
#[path = "../config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "../config_tests_2.rs"]
mod tests2;

#[cfg(test)]
#[path = "../config_resolve_tests.rs"]
mod resolve_tests;
