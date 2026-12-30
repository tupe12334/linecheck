# linecheck

[![Crates.io](https://img.shields.io/crates/v/linecheck.svg)](https://crates.io/crates/linecheck)
[![Downloads](https://img.shields.io/crates/d/linecheck.svg)](https://crates.io/crates/linecheck)
[![docs.rs](https://img.shields.io/docsrs/linecheck)](https://docs.rs/linecheck)
[![License: MIT](https://img.shields.io/crates/l/linecheck.svg)](LICENSE)
[![CI](https://github.com/tupe12334/linecheck/actions/workflows/ci.yml/badge.svg)](https://github.com/tupe12334/linecheck/actions/workflows/ci.yml)

Stop your AI agent from turning one file into a monolith. `linecheck` enforces per-file line limits so bloated files get caught before they pile up.

## Features

- Set per-file or per-glob line limits
- Configurable warn / error thresholds
- Inline ignore comments and config-level excludes
- Works as a CLI, in CI pipelines, and as a library
- Rust core, WASM bindings, and a Go binding via WASI (npm and pip bindings planned)

## Why linecheck?

Counting lines is easy; enforcing a limit is the actual problem. `cloc`, `tokei`, and `scc` report line counts but have no concept of a threshold — no exit code you can gate CI on. Many linters have a file-length rule: ESLint `max-lines`, Pylint `max-module-lines`, SwiftLint `file_length`. Each one gates CI, but only for its own language, so a mixed codebase needs a separate rule, config, and limit per linter, and nothing covers the files no linter reads. A `wc -l` script in CI can fail a build, but every warn/error tier, per-glob override, and ignore rule has to be hand-rolled and re-maintained.

| | `linecheck` | `cloc` / `tokei` / `scc` | Linter file-length rule | `wc -l` script |
| --- | --- | --- | --- | --- |
| Per-file / per-glob thresholds | ✅ | ❌ | depends on the linter (ESLint: `files` globs) | hand-rolled |
| Warn vs. error tiers | ✅ | ❌ | depends on the linter (SwiftLint: yes, ESLint: one severity per file) | hand-rolled |
| CI-friendly exit codes | ✅ | ❌ | ✅ (its own language only) | ✅ (hand-rolled) |
| Language-agnostic | ✅ | ✅ | ❌ | ✅ |
| `.gitignore`-style nested config | ✅ | ❌ | depends on the linter | ❌ |
| `--json` / `--status` for dashboards | ✅ | partial (JSON counts, no limits) | partial (JSON violations, no headroom) | ❌ |

Use `cloc`/`tokei`/`scc` for a one-off repo-wide line-count report. Use `linecheck` when you want that check enforced automatically, per language, per directory, every PR. If your codebase is a single language and its linter already has a file-length rule, that rule may be all you need.

## Installation

**Prebuilt binary** — no Rust toolchain required. Every release ships a self-contained
binary for Linux (`x86_64`, `aarch64`), macOS (Intel, Apple Silicon) and Windows
(`x86_64`), each with a `.sha256` checksum file. Browse them on the
[latest release](https://github.com/tupe12334/linecheck/releases/latest).

```bash
# Newest tag, so this block never goes stale:
TAG=$(curl -fsSL https://api.github.com/repos/tupe12334/linecheck/releases/latest | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p')
# x86_64-unknown-linux-gnu | aarch64-unknown-linux-gnu | x86_64-apple-darwin | aarch64-apple-darwin
TARGET=x86_64-unknown-linux-gnu
ARCHIVE="linecheck-$TAG-$TARGET.tar.gz"
BASE="https://github.com/tupe12334/linecheck/releases/download/$TAG/$ARCHIVE"

curl -LO "$BASE"
curl -LO "$BASE.sha256"
# macOS has no sha256sum, and slim Linux images have no shasum. Use whichever exists.
if command -v sha256sum >/dev/null; then sha256sum -c "$ARCHIVE.sha256"; else shasum -a 256 -c "$ARCHIVE.sha256"; fi
tar xzf "$ARCHIVE"
sudo install "linecheck-$TAG-$TARGET/linecheck" /usr/local/bin/
```

On Windows, download `linecheck-$TAG-x86_64-pc-windows-msvc.zip` from the same release; it
unpacks to a folder holding `linecheck.exe`.

The Linux archives are glibc builds (`-gnu`), so they do not run on musl distributions such
as Alpine — use `cargo install linecheck` there.

**Rust / Cargo**
```bash
cargo install linecheck
```

> npm and pip bindings are coming soon.

**Go**, via [wazero](https://wazero.io) (no cgo): build `crates/wasm-wasi` for
`wasm32-wasip1` and load it from Go — see [`examples/go`](examples/go) for a full
working example.

## Usage

```bash
linecheck [OPTIONS] [PATHS]...
```

Check all files in the current directory using your config:
```bash
linecheck .
```

Override the line limit inline:
```bash
linecheck --max-lines 200 src/
```

Example output:
```
src/main.rs: 450 lines (error threshold: 400)
src/utils.rs: 220 lines (warn threshold: 200)
```

When `warn_message` / `error_message` are set in the matching rule, the message is appended:
```
src/main.rs: 450 lines (error threshold: 400) — Too large to review easily; split this file now
src/utils.rs: 220 lines (warn threshold: 200) — Getting long — consider splitting into submodules
```

See which files are creeping toward their limit before they breach it:
```bash
linecheck --status src/
```
```
src/main.rs   450 / 400  [ERROR]
src/utils.rs  220 / 200  [WARN]
src/lib.rs    180 / 200  90%
src/config.rs  45 / 200  22%
```

For scripting and CI dashboards, use `--json`. Without `--status` it outputs only violations:
```bash
linecheck --json src/
```
```json
[
  {"file":"src/main.rs","lines":450,"limit":400,"percent":112,"status":"error"},
  {"file":"src/utils.rs","lines":220,"limit":200,"percent":110,"status":"warn"}
]
```

Add `--status` to include all files regardless of their status:
```bash
linecheck --status --json src/
```

Each object contains: `file` (path), `lines` (count), `limit` (threshold used), `percent` (lines × 100 / limit), `status` (`"ok"`, `"warn"`, or `"error"`).

## Presets

Use a preset flag to apply a built-in strictness level without writing a config file:

| Flag        | Warn  | Error     |
| ----------- | ----- | --------- |
| `--strict`  | 100   | 100       |
| `--default` | 200   | 400       |
| `--loose`   | 400   | 400       |
| `--free`    | —     | —         |

```bash
linecheck --strict src/
linecheck --loose .
```

Files are flagged when their line count **exceeds** the threshold — a file with exactly N lines is fine; N+1 triggers the flag.

Preset flags are overridden by any [`linecheck.yml`](linecheck.yml) in scope.

## Schema

A JSON Schema for [`linecheck.yml`](linecheck.yml) is published alongside the codebase at [`schema/linecheck.schema.json`](schema/linecheck.schema.json).

**VS Code / any YAML Language Server editor** — add a modeline at the top of your [`linecheck.yml`](linecheck.yml) for inline validation and autocompletion with no plugin configuration required:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/tupe12334/linecheck/main/schema/linecheck.schema.json
```

Alternatively, configure it project-wide via `.vscode/settings.json`:

```json
{
  "yaml.schemas": {
    "https://raw.githubusercontent.com/tupe12334/linecheck/main/schema/linecheck.schema.json": "linecheck.yml"
  }
}
```

## Configuration

`linecheck` resolves configuration like `.gitignore` — a [`linecheck.yml`](linecheck.yml) applies to its directory and all subdirectories recursively. A nested config overrides the parent for everything inside it. If no config is found anywhere, it falls back to built-in defaults: **warn when a file exceeds 200 lines, error when it exceeds 400 lines**.


```
project/
├── linecheck.yml        ← applies to everything
└── src/
    ├── linecheck.yml    ← overrides for src/ and below
    └── generated/
        └── linecheck.yml  ← can relax limits for generated code
```

> **Not sure where to start?** 200 lines is a reasonable warn threshold for most source files — it's enough for a focused module but flags anything that's grown too broad.

Create a [`linecheck.yml`](linecheck.yml) at the root of your project to override the defaults:

```yaml
# yaml-language-server: $schema=https://raw.githubusercontent.com/tupe12334/linecheck/main/schema/linecheck.schema.json

rules:
  - pattern: "**/*.rs"
    warn: 200
    warn_message: "Getting long — consider splitting into submodules"
    error: 400
    error_message: "Too large to review easily; split this file now"
  - pattern: "**/*.ts"
    warn: 150
    warn_message: "Consider breaking this into smaller components"
    error: 300
    error_message: "File exceeds the hard limit — split before merging"

exclude:
  - "**/generated/**"
  - "**/vendor/**"
```

Rules are evaluated in order — the **first matching rule wins**. Put more specific patterns before broader ones.

The optional `warn_message` and `error_message` fields set hints printed alongside violations at each severity level. Both are independent — you can set one, the other, or both. Use them to explain the intent of the limit or point to a team convention.

To point at a config file somewhere other than the resolved [`linecheck.yml`](linecheck.yml), pass `--config`:

```bash
linecheck --config config/linecheck.strict.yml src/
```

An explicit `--config` replaces `.gitignore`-style resolution entirely — the named file applies to every path checked, and nested [`linecheck.yml`](linecheck.yml) files are ignored. Naming a file that does not exist is an error (exit `1`).

CLI flags override config file values. Run `linecheck --help` for all options.

## Ignoring files

**Exclude globs** — add an `exclude` list to [`linecheck.yml`](linecheck.yml) (see above).

**Inline ignore** — add this comment anywhere in the file to exempt it entirely:

```
# linecheck:ignore
```

The file will be skipped regardless of its line count. There is no partial ignore — it's all-or-nothing.

> **Note:** detection is a raw byte scan, so any file that contains the literal string `linecheck:ignore` anywhere (including in string literals or documentation) will be treated as ignored. If your source code references the marker as a string constant, write the colon as `\x3a` in the Rust/C literal so the raw sequence does not appear in the file.

## Exit codes

| Code | Meaning |
| ---- | ------- |
| `0`  | All files within limits (warnings are printed but non-blocking) |
| `1`  | One or more files exceed the error threshold |

## Library usage

Add `linecheck` to your `Cargo.toml` and call `check_file` directly:

```toml
[dependencies]
linecheck = "1.2"
```

```rust
use linecheck::{check_file, CheckOptions, Status};
use std::path::Path;

let result = check_file(
    Path::new("src/main.rs"),
    None,                      // no config file — uses fallback limits
    &CheckOptions::default(),  // warn at 200, error at 400
).unwrap();

match result.status {
    Status::Ok   => println!("ok ({} lines)", result.lines),
    Status::Warn => println!("warn: {} lines exceeds {}", result.lines, result.warn_limit.unwrap()),
    Status::Error => println!("error: {} lines exceeds {}", result.lines, result.error_limit.unwrap()),
}
```

For walking a whole directory tree with config resolution, combine `collect_files` and `ConfigResolver`:

```rust
use linecheck::{collect_files, CheckOptions, ConfigResolver, check_file};
use std::path::PathBuf;

let files = collect_files(&[PathBuf::from("src/")], &[]);
let mut resolver = ConfigResolver::new(None, "linecheck.yml");
let opts = CheckOptions::default();

for path in &files {
    let cfg = resolver.resolve(path);
    let result = check_file(path, cfg.as_ref(), &opts).unwrap();
    println!("{}: {:?}", path.display(), result.status);
}
```

Full API docs at [docs.rs/linecheck](https://docs.rs/linecheck).

## CI examples

See the [`examples/`](examples/) folder for ready-to-use setups:

- `examples/ci/linecheck.sh` — generic CI shell setup (any CI provider)
- `examples/github/workflow.yml` — GitHub Actions workflow (copy to `.github/workflows/linecheck.yml`)
- `examples/typescript-monorepo/` — per-package thresholds in a JS/TS monorepo (`apps/**` vs `packages/**`, generated code excluded)
- `examples/python-monorepo/` — per-directory thresholds in a Python monorepo (`services/**` vs `libs/**`, tests get their own limit, migrations excluded)
- `examples/go/` — calling linecheck from Go via WASI (no cgo)

### GitHub Action

`linecheck` is also available as a composite action ([`action.yml`](action.yml)), so you don't need to copy a workflow file by hand:

```yaml
- uses: tupe12334/linecheck@v1.2.2
  with:
    paths: src/
    args: --strict
```

Pin to a [release tag](https://github.com/tupe12334/linecheck/releases) (or a commit SHA), not `@main`, so a new commit on `main` can't change your CI.

| Input | Default | Description |
| --- | --- | --- |
| `paths` | `.` | Space-separated paths to check |
| `args` | *(empty)* | Extra CLI flags (`--strict`, `--status`, `--json`, ...) |
| `version` | *(latest)* | Pin a specific `linecheck` version |

## Git pre-commit hook

Catch an oversized file before it is committed.

**[pre-commit](https://pre-commit.com) framework** — add this to `.pre-commit-config.yaml`. pre-commit installs `linecheck` for you:

```yaml
repos:
  - repo: local
    hooks:
      - id: linecheck
        name: linecheck
        entry: linecheck
        language: rust
        additional_dependencies: ["cli:linecheck:1.2.1"]
        types: [text]
```

**Plain git hook** — with `linecheck` installed, save this as `.git/hooks/pre-commit` and make it executable (`chmod +x`):

```sh
#!/bin/sh
git diff --cached --name-only --diff-filter=ACMR -z | xargs -0 -r linecheck --
```

Both check only the staged files, as they are in your working tree. Your [`linecheck.yml`](linecheck.yml) rules and `exclude` globs apply. Lockfiles are text files too, so add them to `exclude` if you commit them.

## Related projects

- [moadim](https://moadim.io/) — loop engineering: build, schedule & run agent loops.

## License

[MIT](LICENSE)
