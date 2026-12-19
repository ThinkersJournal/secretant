kind: dependency update
---
Takes configurant 0.15.0. SecretAnt reads configuration only through `Loader` and `Schema` in `tests/own_schema.rs`, so no call site changed; `cargo check --all-targets` and the `own_schema` tests pass.
