kind: deliver says blocked for an entry that cannot be read; clearer messages and README; rpassword 8.0.0, keyring-core 1.1.1
---
`deliver plan` and `secretant::plan` say `blocked` for a placement whose entry is described but cannot be read. With no terminal for the bundle passphrase, `export` and `import` now name `--bundle-passphrase-stdin`. In a build without the `hello` feature, `secretant-mcp`'s `denied` hint now says so and names the features to build with. `rpassword` moves to 8.0.0 and `keyring-core` to 1.1.1.

`README.md` gives the line form of `blocked` and `failed`, says that `--passphrase-env` takes no name and reads `SECRETANT_PASSPHRASE`, that `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path, and that `deliver plan` exits 1 only for `blocked`. `docs/CLAIMS.md` lists the README's claims with the test, CI job or hand check that holds each, and `tests/readme_more_claims.rs` and `crates/secretant-mcp/tests/readme_more_claims.rs` add tests.
