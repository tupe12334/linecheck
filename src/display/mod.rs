mod json;
mod json_helpers;
mod status;
mod table;
mod violations;
pub use json::print_json;
use linecheck::{
    checker::{CheckOptions, check_file},
    config::ConfigResolver,
    result::FileResult,
};
pub use status::print_status;
use std::path::PathBuf;
pub use violations::print_violations;

#[cfg(test)]
mod digits_tests;
#[cfg(test)]
mod json_tests_1a;
#[cfg(test)]
mod json_tests_1b;
#[cfg(test)]
mod json_tests_2;
#[cfg(test)]
mod status_tests;
#[cfg(test)]
mod test_helpers;
#[cfg(test)]
mod violations_message_test;
#[cfg(test)]
mod violations_tests_a;
#[cfg(test)]
mod violations_tests_b;

/// Run `each` on every readable file; returns `true` if any file could not be read.
pub(crate) fn run<F: FnMut(&PathBuf, FileResult)>(
    files: &[PathBuf],
    resolver: &mut ConfigResolver,
    opts: &CheckOptions,
    mut each: F,
) -> bool {
    let mut read_failed = false;
    for f in files {
        if let Err(e) = check_file(f, resolver.resolve(f).as_ref(), opts).map(|r| each(f, r)) {
            eprintln!("Error: {e}");
            read_failed = true;
        }
    }
    read_failed
}
