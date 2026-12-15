---
"linecheck": patch
---

Exit non-zero when a file cannot be read. Previously the CLI printed `Error: reading <file>` but still exited 0, so an unreadable file (permission denied, removed mid-run) let CI pass without checking it.
