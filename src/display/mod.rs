mod json;
mod json_helpers;
mod run;
mod status;
mod table;
mod violations;
pub use json::print_json;
pub(crate) use run::run;
pub use status::print_status;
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
mod run_tests;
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
