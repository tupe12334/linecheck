use super::*;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

#[test]
fn load_config_missing_file_returns_default() {
    let cfg = load_config(Path::new("nonexistent.yml"));
    assert!(cfg.rules.is_empty());
}

#[test]
fn load_config_invalid_yaml_is_an_error() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("bad.yml");
    fs::write(&path, "invalid: [unclosed: {bracket").unwrap();
    let err = try_load_config(&path).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.starts_with("error[LC001]: invalid config file "),
        "{msg}"
    );
    assert!(msg.contains("bad.yml"), "{msg}");
    assert!(msg.contains("fix:"), "{msg}");
}

#[test]
fn load_config_unknown_top_level_key_is_an_error() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("linecheck.yml");
    fs::write(&path, "ruless: []\n").unwrap();
    let msg = try_load_config(&path).unwrap_err().to_string();
    assert!(msg.contains("unknown field `ruless`"), "{msg}");
}

#[test]
fn load_config_unknown_rule_key_is_an_error() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("linecheck.yml");
    fs::write(&path, "rules:\n  - pattern: \"**/*.rs\"\n    warm: 10\n").unwrap();
    let msg = try_load_config(&path).unwrap_err().to_string();
    assert!(msg.contains("unknown field `warm`"), "{msg}");
}

#[test]
fn load_config_unreadable_path_is_an_error() {
    let dir = TempDir::new().unwrap();
    let msg = try_load_config(dir.path()).unwrap_err().to_string();
    assert!(
        msg.starts_with("error[LC002]: cannot read config file "),
        "{msg}"
    );
}

#[test]
fn load_config_empty_file_is_default() {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("linecheck.yml");
    fs::write(&path, "").unwrap();
    assert_eq!(try_load_config(&path).unwrap(), Config::default());
}

#[test]
fn warn_invalid_glob_pattern_does_not_panic() {
    let cfg = Config {
        rules: vec![Rule {
            pattern: "[invalid".into(),
            warn: None,
            error: None,
            warn_message: None,
            error_message: None,
        }],
        exclude: vec!["[also-invalid".into()],
    };
    warn_invalid_patterns(&cfg, Path::new("test.yml"));
}

#[test]
fn load_config_unusable_file_returns_default() {
    let dir = TempDir::new().unwrap();
    assert_eq!(load_config(dir.path()), Config::default());
}
