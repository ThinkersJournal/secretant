kind: Tests for the doctor checks
---
`cargo mutants` on `src/maintain.rs` missed 7 of 22 mutants (the key-derivation floor and a store with no wraps); two new tests catch them all, and `docs/MUTATION-RECORD.md` records both runs. Tests and docs only; no behaviour change.
