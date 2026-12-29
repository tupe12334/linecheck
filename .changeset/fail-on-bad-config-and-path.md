---
"linecheck": minor
---

Exit non-zero instead of passing silently when a config or path is wrong. An invalid `linecheck.yml` (bad YAML, a wrong type, or an unknown key, which is now rejected) or one that cannot be read is an error, and so is a path argument that does not exist. An explicit `--config` must exist even when it is named `linecheck.yml`. A missing default `linecheck.yml` still falls back to the built-in defaults. Errors print a code (`LC001`–`LC007`), the problem and the fix.

Library: the API stays compatible. Every function of the last release keeps its signature: `load_config`, `ConfigResolver::resolve`, `collect_files`, `scan_files`, `check_file` and `file_info`. `load_config` and `ConfigResolver::resolve` still give the defaults or `None` for an unusable config file (now also one with an unknown key, as `Config` and `Rule` now reject unknown keys) and print the coded error on stderr. `scan_files` and `collect_files` print missing paths and unreadable directories as coded errors. New: `try_load_config`, `parse_config`, `ConfigResolver::try_resolve`, `try_check_file`, `scan_files_detailed`, `print_scan_errors`, and the error types `ConfigError`, `PathError`, `ReadError`, `WalkError` and `CwdError`, each with `message()` that gives its code, heading, problem and fix.

WASM bindings: `check` now throws a JS `Error` for an invalid config instead of a string. Its `message` is the full text, and its `code`, `problem` and `fix` fields hold the parts. The WASI `check` result for an invalid config keeps `status` and `message` and adds `code`, `problem` and `fix`.
