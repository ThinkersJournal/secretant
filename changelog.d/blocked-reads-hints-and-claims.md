kind: deliver says blocked for an entry that cannot be read; clearer messages and README; rpassword 8.0.0, keyring-core 1.1.1
---
`deliver plan` and `secretant::plan` say `blocked` for a placement whose entry is described but cannot be read. With no terminal for the bundle passphrase, `export` and `import` now name `--bundle-passphrase-stdin`. In a build without the `hello` feature, `secretant-mcp`'s `denied` hint now says so and names the features to build with. `doctor` names the entries due for rotation when `SECRETANT_ROTATE_BY_DAYS` is set. `SECRETANT_KEYWRAP_METHODS` limits which wraps `init` may make. `SECRETANT_EGRESS_ALLOW` limits the hosts `secretant cloudflare` may call. `rpassword` moves to 8.0.0 and `keyring-core` to 1.1.1. The lockfile takes the newest compatible indirect dependencies.

Cloudflare delivery has had its first live run (one throwaway Worker, dummy values), and the README and roadmap say what that run did and did not cover.

`secretant-mcp` reports its name, `secretant-mcp`, and its version in the MCP `serverInfo`.

`README.md` gives the line form of `blocked` and `failed`, says that `--passphrase-env` takes no name and reads `SECRETANT_PASSPHRASE`, that `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path, and that `deliver plan` exits 1 only for `blocked`. `docs/CLAIMS.md` lists the README's claims with the test, CI job or hand check that holds each, and `tests/readme_more_claims.rs` and `crates/secretant-mcp/tests/readme_more_claims.rs` add tests.

In 0.3.13 the README said to give the passphrase with `--passphrase-env NAME`; that was incorrect; it now says that `--passphrase-env` takes no name and reads `SECRETANT_PASSPHRASE`.

In 0.3.13 the README said `cargo add` may print a `Features:` list of `cloudflare` and `os-keystore`; that was incorrect; it now says that the list also shows `test-base-url`, which is for this crate's own tests.
