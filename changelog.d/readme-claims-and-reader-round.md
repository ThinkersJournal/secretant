kind: README: `--passphrase-env` takes no name; claims table and tests
---
`README.md` now says that `--passphrase-env` takes no name and reads `SECRETANT_PASSPHRASE`, that `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path, and that `deliver plan` exits 1 only for `blocked`. `docs/CLAIMS.md` lists the README's claims with the test, CI job or hand check that holds each, and `tests/readme_more_claims.rs` and `crates/secretant-mcp/tests/readme_more_claims.rs` add the missing tests.
