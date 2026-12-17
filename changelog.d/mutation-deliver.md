kind: Tests for the delivery ledger and errors, and a mutation record
---
`cargo mutants` on `src/deliver.rs` missed 22 of 106 mutants; new unit tests catch 20 of them, and `docs/MUTATION-RECORD.md` names the 2 left and why they cannot be told apart. Tests and docs only; no behaviour change.
