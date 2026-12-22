#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Output};

fn bin(dir: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_linecheck"))
        .arg(".")
        .current_dir(dir)
        .output()
        .unwrap()
}

#[test]
fn unreadable_dir_fails_until_excluded() {
    // An unreadable directory must not be skipped silently: CI would pass
    // without checking any file inside it.
    let tmp = tempfile::TempDir::new().unwrap();
    let locked = tmp.path().join("locked");
    std::fs::create_dir(&locked).unwrap();
    std::fs::write(locked.join("a.txt"), "x\n").unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();

    let first = bin(tmp.path());

    std::fs::write(tmp.path().join("linecheck.yml"), "exclude:\n  - locked\n").unwrap();
    let second = bin(tmp.path());

    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();

    assert!(
        !first.status.success(),
        "expected failure on unreadable dir"
    );
    let stderr = String::from_utf8_lossy(&first.stderr);
    assert!(
        stderr.contains("locked"),
        "expected 'locked' in stderr: {stderr}"
    );
    assert!(
        second.status.success(),
        "expected success once excluded: {}",
        String::from_utf8_lossy(&second.stderr)
    );
}
