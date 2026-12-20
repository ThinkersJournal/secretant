# Upgrading

## After 0.3.6: deleting an entry

`secretant delete NAME` and `Store::delete` are new (the trait method defaults to `StoreError::Unsupported`, so existing `Store` implementations compile unchanged). **After your first delete, older releases refuse the store** (its file says `format` 2 while a deleted name is recorded); upgrade every program that opens the store first. A `put` of the last deleted name returns the file to format 1, and a store that never deleted anything stays format 1.

## After 0.3.1

`secretant deliver plan`, `apply` and `verify` now end each line with the target: `NAME create: /path/to/file`, `NAME in-sync: /path/to/app.env (DB_URL)`, `NAME placed version 3: /path/to/file`. The words are unchanged, and a line still starts with the name and the word, so a script that matches on those keeps working; a script that compared a whole line to `NAME word` must now match the start of it. (Lines for a blocked or failed placement already named the target.)

## 0.2.28 to 0.3.0

Breaking for scripts only; for a program that uses the library nothing changes. Take it with `cargo update -p secretant` (or `cargo add secretant@0.3.0`).

**Behaviour you may meet.** `secretant put` and `secretant rotate` refuse an empty value (nothing on standard input, or only a line break): they print `secretant: the value is empty; nothing was stored` and exit 1, and the store is not changed. A script that stored an empty secret on purpose now fails at that step; the command line has no way to store an empty value (the library's `put` still accepts one).

## 0.2.6 to 0.2.18

No breaking change in this range. Take it with `cargo update -p secretant` (or `cargo add secretant@0.2.18`).

**New behaviour you may meet**
- `StoreError` has a new variant, `Changed` (0.2.15). A save from a `FileStore` handle returns it when the store file is a different image from the one the handle last read or wrote; nothing is written. Open the store again and repeat the change. `StoreError` is `#[non_exhaustive]`, so a `match` already needs a wildcard arm; `SecretReader` reports it as `ReadError::Unreachable`. The README has a retry example.
- `secretant deliver` and `secretant cloudflare` (0.2.18) say which field of a bad manifest is wrong, instead of one fixed sentence. Scripts that matched the old sentence "the manifest is not valid" still match its start.
- `secretant deliver plan` (next release after 0.2.18) reports a placement whose parent directory is missing as `blocked` and exits 1; it used to say `create` and exit 0 although `apply` would fail. `Action` and `DeliverError` each gain one variant (both `#[non_exhaustive]`). `apply` now prints the target path after a failure.
- `secretant-mcp` (not published) gained an off-by-default `audit` feature (0.2.13).

**Dependencies moved** (0.2.12, 0.2.14): `windows-sys` 0.101, `rmcp` 3.15, `with-secret` and `user-request` 0.19.3, `lane-state` 0.39.5, `clap`, `getrandom`, `serde`, `zeroize`, `tokio`, and the keyring store crates. The `configurant` dev-dependency is at 0.14.1 (0.2.17). If you also depend on `lane-state`, one version of it is now enough in your tree.

**Docs and examples**: `examples/quickstart.rs` is now a 12-line file (0.2.9) and the README has first-run notes, the store path per platform and a worked `deliver` manifest (0.2.17).

Full list: `CHANGELOG.md`.
