kind: Tests for the Cloudflare delivery and its mutation record
---
`cargo mutants` on `src/cloudflare.rs`, run with its integration tests, missed 6 of 55 mutants; four new tests catch them all (error sentences, the ledger key, the bulk limit, tokens that cannot be a header). `docs/MUTATION-RECORD.md` records the runs. Tests and docs only; no behaviour change.
