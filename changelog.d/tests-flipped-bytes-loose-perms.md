kind: tests and docs
---
New tests: `tests/cli.rs` loosens a delivered file by hand and checks that `secretant deliver verify` prints `loose-permissions` (exit 1, no value) and that `apply` repairs it; `tests/flipped_bytes.rs` changes one byte at every position of a store file, and of a backup through `check_backup` and `restore`, and requires the change to be refused (a refused restore leaves no file) or to leave the contents as they were. CI now also runs the build and test job on macos-latest. The ROADMAP status and row 13 match what CI runs (`.github/workflows/ci.yml`).
