---
"linecheck": minor
---

Exit non-zero instead of passing silently when a config or path is wrong. An invalid `linecheck.yml` (bad YAML, a wrong type, or an unknown key, which is now rejected) or one that cannot be read is an error, and so is a path argument that does not exist. An explicit `--config` must exist even when it is named `linecheck.yml`. A missing default `linecheck.yml` still falls back to the built-in defaults. Errors print a code (`LC001`–`LC007`), the problem and the fix.

Library: the API stays compatible. `load_config` still returns a `Config`; for an unusable file (now including one with an unknown key) it reports the error on stderr and returns the defaults. New: `try_load_config`, `parse_config`, `ConfigResolver::try_resolve`, `ConfigError`, `PathError`, `ReadError` and `WalkError`.
