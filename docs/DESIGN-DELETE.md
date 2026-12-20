# Design: deleting an entry (`Store::delete`)

Status 2026-12-20: **ruled by pm-ants (A with tombstones; default `Unsupported`; `--purge-previous` an option; typed-back name only); built on `lane/secretant-d40`.** Asked for by pm-ants (audit C5, rule 6.31: work is not held for a lack of demand). Replaces the "not in v1" line in `docs/DESIGN.md` section 4.2.

## What is wanted

A person (not an agent) can remove a secret they no longer use, so the store stops holding a value that nothing needs: a rotated-away API key, a retired school's credential. Today `put` only adds versions, so the value stays forever.

## Options

| | What it does | For | Against |
|---|---|---|---|
| A. **Remove the entry** (all versions) in one save, leave a *tombstone* (name, last version number, time; no value) | The value is gone from the live file after the save | The value really leaves the file; version numbers are never reused, so a delivered file's recorded version cannot match a different later secret | One more field in the payload (`deleted`), a format-version question (below) |
| B. Remove with no tombstone | Same | Simplest payload | A later `put` of the same name restarts at version 1, and a delivery ledger entry saying "version 1" then looks `in-sync` with different data |
| C. Hide only (a `deleted` flag, ciphertext kept) | `get` and `list` stop returning it | Reversible | The value stays in the file; not a deletion |
| D. Delete one version only | Removes a single version | Removes a leaked old value but keeps the entry | A second operation; ask for it separately when someone needs it |

**Recommendation: A.** It is the only one that removes the value and cannot make a stale record look current.

## Shape (A)

- `Store::delete(&mut self, name: &str) -> Result<u32, StoreError>` returns the last version number the entry had. `NotFound` for an unknown name. It saves through the same path as `put`, so it is behind the same `Changed` check: a handle that is out of date is refused and nothing is written.
- Adding a required method to the public `Store` trait breaks outside implementers, which is a **Breaking** change before 1.0 (0.n to 0.n+1), so the gate allocates it as such. Alternative with no break: a default method returning `StoreError::Unsupported`; recommended instead, so `FileStore` implements it and adapters need no change.
- Payload: `{ "entries": {...}, "deleted": { "<name>": { "last_v": 3, "at": <unix seconds> } } }`. A `put` of a deleted name continues from `last_v + 1` and removes the tombstone. Whether an older reader can open a file with `deleted`: the reader ignores unknown payload keys today, which this must be tested against; if it does not, `format` goes to 2 and `docs/FORMAT.md` says so (a reader refuses a format it does not know).

## What a delete leaves behind (stated in the README, not hidden)

- **`.prev`**: every save copies the old file to `<store>.prev`, so right after a delete the previous generation still holds the value. `delete` takes `--purge-previous` (library: a second call, `FileStore::drop_previous`): after the new file is written and read back, it removes `.prev`. Without it the next save overwrites `.prev`, which then no longer holds the entry. The default keeps the safety net; the option exists because a person deleting a leaked key wants the copy gone.
- **Backups and export bundles** made earlier keep the value. Nothing here can reach them; the README says so in the sentence that introduces delete. `restore` of an older backup brings the entry back, and `import` of an older bundle re-adds it as new (the dry run lists it as `new`, and names it as deleted here).
- **Delivered files** (a placed file, an environment file, a Cloudflare Worker secret) are not touched. `deliver verify` for a deleted name reports the existing store error (a name the store does not have) rather than `in-sync`. Removing delivered copies is a separate, explicit step; a delete that also reached into targets would be a second destructive operation behind the first.
- Memory and swap: unchanged from today (zeroize on drop; not locked).

## Consent and logging

- **A person only.** No agent tool: `secretant-mcp` gets no `delete` tool, and `list_names`/`ledger_read` stay as they are. A test fails if the tool list gains one.
- **CLI**: `secretant delete NAME` asks on the terminal for the name typed back (no yes/no, so a stray Enter cannot confirm). Without a terminal it needs `--confirm NAME`, which must equal `NAME`. Neither form reads the value; the command prints `NAME deleted (last version N)` and nothing else.
- **Record**: the store holds the tombstone (name, last version, time), which is the durable record and carries no value; `secretant list --deleted` prints tombstones. The delivery ledger is not edited by a delete (its entries still name the version that was placed). In `secretant-mcp` nothing changes: it has no delete tool, so its own record gets no delete line.
- **Errors** name a class only (`not found`, `changed`, `io`), never the name's neighbours or a value.

## Tests first (each known-bad: it fails before the code exists)

1. `delete` removes the entry: `get` and `list` no longer return it; a canary value is absent from the saved file (plaintext, base64, hex searched, as `tests/cli.rs` does) and from a re-read of the store.
2. A `put` after a delete returns `last_v + 1`, never 1; a delivery ledger recorded at version 2 reports `stale`, not `in-sync`, for the new value.
3. A stale handle's `delete` returns `Changed` and writes nothing; two handles, as in `tests/two_writers.rs`.
4. After `delete` without `--purge-previous`, `.prev` still holds the entry (stated behaviour); with it, `.prev` is absent and the live file reads back.
5. Every flipped byte of a store with a tombstone is refused or leaves the contents as they were (extends `tests/flipped_bytes.rs`).
6. A store with `deleted` in the previous release's reader: **run 2026-12-20 with secretant 0.3.5 from crates.io against a store written by the first draft of this code (`format` 1 with the key): it opened it, ignored `deleted`, and after its own save the record was gone and a later `put` returned version 1 again.** pm-ants ruled: `format` 2 while the map is not empty, 1 otherwise. **Re-run 2026-12-20 with the 0.3.5 binary from crates.io against a format 2 store made by this branch's CLI (`put keep`, `put gone`, `delete gone --confirm gone`): `list` and `put` both exit 1 with "the store file has a format this version cannot read; use a newer version of SecretAnt", and the file still says `format` 2 afterwards. Putting `gone` again with the new CLI answered `version 2` and the file said `format` 1; 0.3.5 then listed `gone` and `keep` (control).**
7. The CLI: wrong typed-back name changes nothing; `--confirm` with a different name changes nothing; no value in any output.
8. `secretant-mcp` lists exactly its four tools.
9. Mutation run over the new functions (`docs/MUTATION-RECORD.md`), with the slot.

## Questions for the ruling

1. Option A with tombstones (recommended) or B.
2. A default `Unsupported` method (recommended) or a required method (Breaking).
3. `--purge-previous` as an option (recommended) or always.
4. Is a person-only delete enough, or should it also pass the consent step (Windows Hello) used for placements? Recommended: the typed name only for v1 (the store's owner is at the terminal); consent when a non-terminal front end exists.
