//! Exit path for CLI errors that stop the run.
use std::fmt::Display;

/// Print `err` to stderr and exit with status 1.
pub fn fail(err: &dyn Display) -> ! {
    eprintln!("{err}");
    std::process::exit(1)
}
