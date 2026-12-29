use super::*;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

#[test]
fn try_resolve_explicit_invalid_yaml_is_error() {
    let dir = TempDir::new().unwrap();
    let cfg_path = dir.path().join("linecheck.yml");
    fs::write(&cfg_path, "invalid: [unclosed").unwrap();
    let mut resolver = ConfigResolver::new(Some(cfg_path), "linecheck.yml");
    let err = resolver.try_resolve(&dir.path().join("f.txt")).unwrap_err();
    assert!(err.to_string().starts_with("error[LC001]"));
}

#[test]
fn try_resolve_nested_invalid_hierarchical_config_is_error() {
    let dir = TempDir::new().unwrap();
    let sub = dir.path().join("sub");
    fs::create_dir(&sub).unwrap();
    fs::write(dir.path().join("linecheck.yml"), "rules: 5\n").unwrap();
    let mut resolver = ConfigResolver::new(None, "linecheck.yml");
    assert!(resolver.try_resolve(&sub.join("f.txt")).is_err());
}

#[test]
fn try_resolve_missing_explicit_config_is_error() {
    let dir = TempDir::new().unwrap();
    let mut resolver = ConfigResolver::new(Some(dir.path().join("nope.yml")), "linecheck.yml");
    let err = resolver.try_resolve(&dir.path().join("f.txt")).unwrap_err();
    assert!(err.to_string().starts_with("error[LC003]"));
}

#[test]
fn resolve_treats_an_invalid_config_as_absent_each_time() {
    let dir = TempDir::new().unwrap();
    let mut resolver = ConfigResolver::new(Some(dir.path().join("nope.yml")), "linecheck.yml");
    for name in ["a.txt", "b.txt"] {
        assert!(resolver.resolve(&dir.path().join(name)).is_none());
    }
}

#[test]
fn try_resolve_parentless_path_is_none() {
    let mut resolver = ConfigResolver::new(None, "linecheck.yml");
    assert!(resolver.try_resolve(Path::new("")).unwrap().is_none());
}

#[test]
fn try_resolve_valid_config_is_cached() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("linecheck.yml"),
        "exclude:\n  - target/**\n",
    )
    .unwrap();
    let file = dir.path().join("f.txt");
    let mut resolver = ConfigResolver::new(None, "linecheck.yml");
    let first = resolver.try_resolve(&file).unwrap().unwrap();
    let second = resolver.try_resolve(&file).unwrap().unwrap();
    assert_eq!(first, second);
    assert_eq!(first.exclude, vec!["target/**".to_string()]);
}
