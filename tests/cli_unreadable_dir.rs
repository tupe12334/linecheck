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
    // Root reads it anyway, so the check proves nothing there.
    let Err(_) = std::fs::read_dir(&locked) else {
        return;
    };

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
        stderr.contains("error[LC007]") && stderr.contains("locked"),
        "expected LC007 for 'locked' in stderr: {stderr}"
    );
    assert!(
        second.status.success(),
        "expected success once excluded: {}",
        String::from_utf8_lossy(&second.stderr)
    );
}

#[test]
fn unreadable_file_fails_with_cause() {
    let tmp = tempfile::TempDir::new().unwrap();
    let file = tmp.path().join("a.txt");
    std::fs::write(&file, "x\n").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    let Err(_) = std::fs::read(&file) else { return }; // root reads it anyway
    let out = bin(tmp.path());
    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("error[LC006]") && stderr.contains("problem: permission denied"),
        "{stderr}"
    );
}

#[test]
fn excluded_file_passed_directly_is_skipped() {
    // A file given as a direct argument must still honor `exclude`.
    let tmp = tempfile::TempDir::new().unwrap();
    std::fs::write(tmp.path().join("linecheck.yml"), "exclude:\n  - skip.txt\n").unwrap();
    std::fs::write(tmp.path().join("skip.txt"), "x\n".repeat(500)).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_linecheck"))
        .arg("skip.txt")
        .current_dir(tmp.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "expected success for excluded file: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
