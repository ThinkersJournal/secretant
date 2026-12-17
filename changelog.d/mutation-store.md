kind: Tests for the store file and a mutation record for it
---
`cargo mutants` on `src/store.rs` (default features, Windows) missed 100 of 293 mutants; new tests catch 30 of them, 66 more are in code behind a `cfg` that build does not compile, and the last 4 are equivalent mutants, all named in `docs/MUTATION-RECORD.md`. Tests and docs only; no behaviour change.
