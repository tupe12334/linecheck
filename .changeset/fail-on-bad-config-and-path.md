---
"linecheck": patch
---

Exit non-zero instead of passing silently when a config or path is wrong. An invalid `linecheck.yml` (bad YAML, a wrong type, or an unknown key, which is now rejected) or one that cannot be read is an error, and so is a path argument that does not exist. An explicit `--config` must exist even when it is named `linecheck.yml`. A missing default `linecheck.yml` still falls back to the built-in defaults. Errors print a code (`LC001`–`LC004`), the file, the problem and the fix. Library: `load_config` now returns `Result<Config, ConfigError>`, and `ConfigResolver::try_resolve` was added.
