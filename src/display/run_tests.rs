use super::run;
use super::test_helpers::{make_file, resolver, unlimited};
use std::fs;
use tempfile::TempDir;

#[test]
fn run_fails_and_skips_a_file_with_an_invalid_config() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("linecheck.yml"), "rules: 5\n").unwrap();
    let file = make_file(&dir, "a.txt", 1);
    let mut checked = 0;
    assert!(run(&[file], &mut resolver(), &unlimited(), |_, _| {
        checked += 1;
    }));
    assert_eq!(checked, 0);
}
