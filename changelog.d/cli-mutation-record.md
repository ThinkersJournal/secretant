kind: tests for what cargo-mutants missed in the command line; updated auditant to 0.4.8
---
The `secretant` binary's words and messages now come from small functions with unit tests (the store path rules, the doctor tags, the names `run` accepts, every plan and verify word, every delivery and Cloudflare error sentence), where a `--jobs 1` run of cargo-mutants had found 31 of 88 changes to `src/main.rs` unnoticed. The results of both runs are in `docs/MUTATION-RECORD.md`. `secretant-mcp` (feature `audit`) uses auditant 0.4.8, and CI now runs clippy over `secretant-mcp` and its tests.
