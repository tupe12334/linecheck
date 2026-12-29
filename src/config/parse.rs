use super::{Config, ConfigError};

/// Parse in-memory `linecheck.yml` text, for hosts with no filesystem such as the WASM bindings.
///
/// # Errors
///
/// Returns [`ConfigError::Parse`] when the text is not a valid config.
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    serde_yaml::from_str(text).map_err(|e| ConfigError::Parse {
        path: "linecheck.yml".into(),
        message: e.to_string(),
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn rejects_an_unknown_key_with_lc001() {
        assert!(super::parse_config("exclude: []\n").is_ok());
        let err = super::parse_config("ruless: []\n").unwrap_err();
        assert!(err.to_string().starts_with("error[LC001]"), "{err}");
    }
}
