use crate::error::{ConfigError, CwdError, PathError, ReadError, WalkError};
use std::error::Error;
use std::io;

#[test]
fn errors_keep_their_source() {
    let io = || io::Error::other("disk gone");
    let read = ConfigError::Read {
        path: "c.yml".into(),
        source: io(),
    };
    assert_eq!(read.source().unwrap().to_string(), "disk gone");
    assert!(
        ConfigError::NotFound {
            path: "c.yml".into()
        }
        .source()
        .is_none()
    );
    assert!(CwdError(io()).source().is_some());
    let file = ReadError {
        path: "f".into(),
        source: io(),
    };
    assert_eq!(file.source().unwrap().to_string(), "disk gone");
}

#[test]
fn walk_error_names_the_directory_in_plain_words() {
    let source = walkdir::WalkDir::new("/linecheck-missing-dir")
        .into_iter()
        .next()
        .unwrap()
        .unwrap_err();
    let e = WalkError { source };
    assert!(e.source().is_some());
    let text = e.to_string();
    assert!(
        text.starts_with("error[LC007]: cannot read directory /linecheck-missing-dir\n"),
        "{text}"
    );
    assert!(text.contains("problem: entity not found\n"), "{text}");
}

#[test]
fn in_memory_parse_error_names_no_file_and_no_rerun() {
    let e = ConfigError::Parse {
        path: None,
        message: "bad".into(),
    };
    assert_eq!(
        e.to_string(),
        "error[LC001]: invalid config\n  problem: bad\n  fix: correct the config as the problem above describes"
    );
    assert_eq!(e.message().code, "LC001");
}

#[test]
fn every_error_prints_its_code() {
    let io = || io::Error::other("disk gone");
    for (text, code) in [
        (PathError { path: "p".into() }.to_string(), "LC004"),
        (CwdError(io()).to_string(), "LC005"),
        (
            ReadError {
                path: "f".into(),
                source: io(),
            }
            .to_string(),
            "LC006",
        ),
    ] {
        assert!(text.starts_with(&format!("error[{code}]: ")), "{text}");
    }
}
