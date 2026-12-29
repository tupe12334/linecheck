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
fn config_error_still_reports_missing_paths() {
    let tmp = project(Some("ruless: []\n"));
    for args in [&["nope"][..], &["--config", "custom.yml", "nope"]] {
        let out = run_in(tmp.path(), args);
        assert_eq!(out.status.code(), Some(1));
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains("error[LC004]"), "{stderr}");
        assert!(
            stderr.contains("error[LC001]") || stderr.contains("error[LC003]"),
            "{stderr}"
        );
    }
}

#[test]
fn wrong_types_are_named_in_plain_words() {
    for (yaml, expected) in [
        ("text\n", "expected `rules` and `exclude` keys"),
        ("rules:\n  - text\n", "expected a rule with a `pattern` key"),
        (
            "rules:\n  - pattern: a\n    warn: many\n",
            "expected a whole number",
        ),
    ] {
        let tmp = project(Some(yaml));
        let out = run_in(tmp.path(), &["."]);
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert!(stderr.contains(expected), "{stderr}");
    }
}
