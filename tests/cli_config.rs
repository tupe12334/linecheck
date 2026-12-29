use std::process::{Command, Output};

fn run_in(dir: &std::path::Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_linecheck"))
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap()
}

fn project(config: Option<&str>) -> tempfile::TempDir {
    let tmp = tempfile::TempDir::new().unwrap();
    std::fs::write(tmp.path().join("a.txt"), "x\n").unwrap();
    if let Some(text) = config {
        std::fs::write(tmp.path().join("linecheck.yml"), text).unwrap();
    }
    tmp
}

#[test]
fn malformed_config_exits_nonzero_with_error_code() {
    // A broken linecheck.yml must fail the run: silently using defaults would
    // stop the user's rules from being enforced while CI keeps passing.
    let tmp = project(Some("rules: [unclosed\n"));
    let out = run_in(tmp.path(), &["."]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("error[LC001]: invalid config file"),
        "{stderr}"
    );
    assert!(stderr.contains("linecheck.yml"), "{stderr}");
    assert!(stderr.contains("fix:"), "{stderr}");
}

#[test]
fn unknown_config_key_exits_nonzero_and_names_the_key() {
    let tmp = project(Some("ruless: []\n"));
    let out = run_in(tmp.path(), &["."]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("unknown field `ruless`"), "{stderr}");
}

#[test]
fn explicit_missing_config_file_exits_nonzero() {
    let tmp = project(None);
    let out = run_in(tmp.path(), &["--config", "custom.yml", "."]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("error[LC003]"), "{stderr}");
    assert!(stderr.contains("custom.yml"), "{stderr}");
}

#[test]
fn explicit_config_with_unknown_key_exits_nonzero() {
    let tmp = project(None);
    std::fs::write(tmp.path().join("custom.yml"), "exclud: []\n").unwrap();
    let out = run_in(tmp.path(), &["--config", "custom.yml", "."]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown field `exclud`"));
}

#[test]
fn unreadable_config_exits_nonzero_with_lc002() {
    let tmp = project(None);
    std::fs::create_dir(tmp.path().join("custom.yml")).unwrap();
    let out = run_in(tmp.path(), &["--config", "custom.yml", "."]);
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("error[LC002]: cannot read config file"),
        "{stderr}"
    );
    assert!(!stderr.contains("os error"), "{stderr}");
}

#[test]
fn valid_config_exits_zero() {
    let tmp = project(Some("exclude:\n  - \"*.md\"\n"));
    assert!(run_in(tmp.path(), &["."]).status.success());
}

#[cfg(target_os = "linux")]
#[test]
fn removed_working_directory_exits_nonzero() {
    let tmp = tempfile::TempDir::new().unwrap();
    let out = Command::new("sh")
        .args(["-c", "rmdir \"$1\" && exec \"$0\""])
        .arg(env!("CARGO_BIN_EXE_linecheck"))
        .arg(tmp.path())
        .current_dir(tmp.path())
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("error[LC005]"));
}
