kind: tests and docs
---
A command-line test now loosens a delivered file by hand and checks that `secretant deliver verify` prints `loose-permissions` for it, exits 1, shows no value, and that `apply` makes it `in-sync` again (`tests/cli.rs`, run on Windows and Unix). The ROADMAP status and row 13 now match what CI runs (`.github/workflows/ci.yml`).
