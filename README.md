# SecretAnt

One place, controlled by its owner, where a person or school keeps their secrets: an encrypted file store with versions, a read API for programs, a command line, and delivery of values to files, environment files and (feature `cloudflare`) Cloudflare Workers. Status: pre-1.0; the first line of releases with functionality.

**Same-user limit, stated first:** SecretAnt keeps a store file private to its owner and encrypted at rest. It does not defend against another
program running as the same user: such a program can do what SecretAnt's own read API does. It also has no recovery path of ours: lose every way
of opening the store and the secrets are gone.

**0.2.x is breaking relative to 0.1.5** (pre-1.0, so the second number; 0.2.0 was never published): the minimum Rust version rises from 1.88 to 1.95. New since 0.1.5: SecretAnt's own ConfigurAnt schema (`configurant.toml`), and the off-by-default feature `os-keystore`, which lets `Unlock::Os` and `FileStore::add_os_wrap` use the macOS Keychain and the Linux Secret Service as well as Windows DPAPI (`cargo add secretant --features os-keystore`). 0.2.2 lets `secretant init --add-os` make that wrap and the flag `--os` open the store with it; 0.2.3 adds the Linux `systemd-creds` fallback (wrap kind `os-systemd-creds`).

## Ten lines

Add the crate, and `tempfile` too: the example keeps its store in a throwaway directory (a real program would not need `tempfile`).

```sh
cargo add secretant
cargo add tempfile
```

`cargo add` may print a `Features:` list (`cloudflare`, `os-keystore`): the list also shows `test-base-url`, which is for this crate's own tests, not for a build you install or ship. All are optional and stay **off** unless you ask for them (for example `cargo add secretant --features cloudflare`).

The lines starting `# ` below are hidden on rendered pages; they wrap the example in `fn main() -> Result<(), Box<dyn std::error::Error>>` and create that directory.

```rust
use secretant::{FileStore, KdfParams, ReadConfig, ReadUnlock, SecretReader, SecretValue, Store};
use std::{collections::BTreeMap, time::Duration};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let dir = tempfile::tempdir()?;
let path = dir.path().join("store.json");
let pass = || SecretValue::from_string("a long passphrase".into());
// Passphrase-hashing (KDF) costs made tiny for this example only: `FileStore::create` has safe defaults.
let cheap = KdfParams { m_kib: 64, t: 1, p: 1 };
let mut store = FileStore::create_with_params(&path, &pass(), cheap)?;
store.put("API_TOKEN", SecretValue::from_string("s3cret".into()), BTreeMap::new())?;

let config = ReadConfig { path, unlock: ReadUnlock::Passphrase(pass()), timeout: Duration::from_secs(10) };
let reader = SecretReader::open(config)?;
assert_eq!(reader.get("API_TOKEN")?.expose(), b"s3cret");
# Ok(())
# }
```

The same from the command line, installed with `cargo install secretant` (add `--features cloudflare` for `secretant cloudflare`); the value is read from standard input or the terminal, never an argument:

```sh
secretant init                       # on a terminal: asks for a new passphrase, twice, no echo (from a script, no terminal: `secretant --passphrase-env init`, see the notes below)
export SECRETANT_PASSPHRASE='the passphrase you chose'   # read only because --passphrase-env asks for it by name
echo -n 's3cret' | secretant --passphrase-env put API_TOKEN
secretant --passphrase-env run API_TOKEN -- my-program   # the value is in the program's environment only
```

In Git Bash on Windows, write `cmd //c` (not `cmd /c`) after `--`, or set `MSYS_NO_PATHCONV=1`: see the notes below.

A long-running service that writes should treat `StoreError::Changed` as "open again and repeat", not as a failure. The two handles below stand in for two programs; the second save is refused, and the retry reopens the store and succeeds:

```rust
use secretant::{FileStore, KdfParams, SecretValue, Store, StoreError};
use std::collections::BTreeMap;
use std::path::Path;

fn put_with_retry(path: &Path, pass: &SecretValue, name: &str, value: &str) -> Result<(), StoreError> {
    for _ in 0..3 {
        let mut store = FileStore::open(path, pass)?;
        match store.put(name, SecretValue::from_string(value.into()), BTreeMap::new()) {
            Err(StoreError::Changed) => continue, // another program saved first: open again, repeat
            other => return other.map(|_| ()),
        }
    }
    Err(StoreError::Changed)
}

# fn main() -> Result<(), Box<dyn std::error::Error>> {
# let dir = tempfile::tempdir()?;
let path = dir.path().join("store.json");
let pass = SecretValue::from_string("a long passphrase".into());
let cheap = KdfParams { m_kib: 64, t: 1, p: 1 };
FileStore::create_with_params(&path, &pass, cheap)?;

let mut first = FileStore::open(&path, &pass)?;
let mut second = FileStore::open(&path, &pass)?;
first.put("A", SecretValue::from_string("1".into()), BTreeMap::new())?;
// `second` read the file before `first` saved, so its save is refused:
assert!(matches!(second.put("B", SecretValue::from_string("2".into()), BTreeMap::new()), Err(StoreError::Changed)));
// The retry opens the store afresh and keeps both entries:
put_with_retry(&path, &pass, "B", "2")?;
assert_eq!(FileStore::open(&path, &pass)?.list().len(), 2);
# Ok(())
# }
```

Notes for a first run:
- `secretant init` asks on the terminal; from a script or an agent (no terminal) give the passphrase with `--passphrase-env` (it takes no name and reads `SECRETANT_PASSPHRASE`) or `--passphrase-stdin`, for example `secretant --passphrase-env init`. On success `init` prints nothing (with `--recovery`, the key on standard output and a reminder to keep it on standard error); it makes the store's parent directory if needed. Where a store is already there it refuses (`a store already exists at that path`), and `rotate` of a name that is not in the store says `no such entry`; both exit 1. `secretant init --recovery` also makes a recovery key and prints it once, on standard output: keep it apart from the store, and pass `--recovery-stdin` to open the store with it. The command line adds a recovery key only at `init`. With `--recovery-stdin` the key is the first line of standard input, and with `--passphrase-stdin` the passphrase is, so for `put` and `rotate` the value follows it. The command line has no command that adds a wrap to an existing store (which `doctor` may advise); in the library, `FileStore::add_recovery_wrap`, `add_os_wrap` and `add_passphrase_wrap` do. `init --recovery` (and `--add-os`) write the store twice, so `store.json.prev` is there at once. After the first change (a `put`, say) a file `store.json.prev` appears next to the store file: the previous generation of the same encrypted store, as safe to keep as the store itself. Giving a value as a command-line argument (`put NAME value`) is refused with "wrong usage" on purpose: a value must come from standard input or the terminal, so it never lands in a shell history or process list.
- `put` and `rotate` print `version N`; `get` prints the value with no newline after it. A value piped to `put` or `rotate` loses one final line break (LF or CRLF); line breaks inside it are kept. `run` takes one name or several, comma-separated (`run A,B -- my-program`), and exits with the program's exit status. It starts the program directly, not through a shell, so on Windows name a script with its extension (`my-program.cmd`). Earlier versions of an entry are kept: `get NAME --version N` reads one.
- The store file is `--store PATH`, else the environment variable `SECRETANT_STORE`, else `%APPDATA%\secretant\store.json` on Windows and `$XDG_CONFIG_HOME/secretant/store.json` (`~/.config/secretant/store.json`) elsewhere.
- `put` and `rotate` refuse an empty value (nothing on standard input, or only a line break) with "the value is empty; nothing was stored" and exit 1, so a failed command in front of the pipe cannot overwrite a secret with nothing. The command line has no way to store an empty value; the library does not refuse one.
- `secretant doctor` can also name the entries due for rotation: with `SECRETANT_ROTATE_BY_DAYS=90` it prints one `warn NAME: not changed for 90 days or more; rotate it` line for each entry whose latest version is that old. These lines do not change the exit status. Unset is off; `0` names every entry; anything but a number of days is wrong usage. It needs an unlock, so `--header-only` prints none.
- `SECRETANT_KEYWRAP_METHODS` (a comma-separated list of `passphrase`, `recovery`, `os`) limits what `init` may make: `--recovery` or `--add-os` that is not listed, or a list without `passphrase` (`init` always makes that wrap), is refused and nothing is created. Listing a method never adds it. Unset changes nothing; a name that is none of the three is wrong usage. It does not change an existing store.
- `SECRETANT_DELIVERY_TARGETS` (directories, written like `PATH`: separated by `;` on Windows and `:` elsewhere) limits where `secretant deliver` may write: if it is set and a file in the manifest is not in one of them or below, `plan` and `apply` refuse the whole manifest before the store is opened, and nothing is written. It names no target, so it cannot send a value anywhere else. Unset changes nothing, while set but empty allows no directory; `verify` writes nothing and is not limited; the library calls do not read it.
- `secretant retire NAME` says which replaced versions of an entry are old, and `retire NAME --apply` drops them with their values. `SECRETANT_RETIRE_AFTER_DAYS` gives the age: a version is old once the one that replaced it is that many days old. Without the setting the command is refused. The setting alone never deletes anything (not on `put`, `rotate`, `get` or `doctor`); with it, `doctor` prints `warn NAME: N old version(s) can be retired`. The latest version always stays and numbering goes on. The values stay in `<store>.prev` until the next change, and in any backup or export bundle made earlier (`export` writes every kept version). Asking for a dropped version afterwards answers `no such entry`, although the name still exists.
- `SECRETANT_EGRESS_ALLOW` (hosts, comma-separated) limits where `secretant cloudflare` may send: if it is set and does not list `api.cloudflare.com`, the command is refused before the store is opened and nothing is sent. Unset changes nothing. It is a check in this command, not a firewall, and the library calls do not read it.
- In Git Bash on Windows, a program name or argument after `--` that starts with `/` is rewritten as a path: `secretant run API_TOKEN -- cmd /c "echo %API_TOKEN%"` opens an interactive `cmd` instead. Write `cmd //c ...`, or set `MSYS_NO_PATHCONV=1` for the command (both ran as shown in Git Bash; `sh -c 'echo $API_TOKEN'` needs neither). `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path, so give that as `C:/...`, not `/c/...`. This is Git Bash's behaviour, checked by hand on 2026-12-24, not by a test.
- In the library, `FileStore::create` needs the target file to be absent, every `put` is written to disk before it returns, and `SecretReader::get(..)?.expose()` gives the value as bytes (`&[u8]`).
- Delivery reads a JSON manifest. Each placement writes the whole value to a file, or one `VAR=value` line to an env file, keeping its other lines and replacing an existing `VAR` line. A value with a line break or bytes that are not text cannot go in an env file: `apply` says `failed`, and `plan` does not check for it.

```json
{"placements": [
  {"name": "API_TOKEN", "file": "/run/app/api-token"},
  {"name": "API_TOKEN", "env_file": "/run/app/app.env", "var": "API_TOKEN"}
]}
```

  Use native paths for your system (on Windows `C:/Users/you/app/token`, not a Git Bash `/c/...` path), and make sure each target's parent directory exists. `secretant deliver plan manifest.json` shows what would happen, `apply` does it, `verify` compares; none prints a value.

  A manifest that cannot be read or is not valid is refused with a sentence saying so, exit 1.

  What each says, one line per placement, in the order of the manifest, `NAME word: TARGET`, or `NAME word: reason: TARGET` for `blocked` and `failed` (for an environment file the target ends with the variable in parentheses; never a value): `plan` prints `create`, `update`, `unchanged` or `blocked` (the parent directory is missing, or the entry is not in the store or cannot be read from it; the line says which); `apply` prints `placed version N` or `failed` with the cause; `verify` prints `in-sync`, `stale` (a newer version exists), `drifted` (it holds a value no version placed, as after a hand edit), `version-gone` (the version last placed is no longer in the store, as after the name was deleted and put again or an older backup restored, so the target cannot be compared with it; `apply` places the current value), `missing`, `loose-permissions` (right value, readable by other users) or `unreadable` (the stored entry or the target could not be read; a name you have since deleted shows this). Where the target's parent directory is missing, `plan` says `blocked` and `verify` says `missing`. `update` covers a target that drifted or is readable by other users, and also one that cannot be read (a directory in its place), where `apply` then says `failed`. The exit status is 0 when everything is fine, 1 when any placement is blocked, failed or not in sync, and 2 for a wrong command line; `plan` exits 1 only when a line says `blocked`. `deliver` keeps its ledger in `manifest.json.ledger.json` beside the manifest (the manifest's file name with `.ledger.json` added): names, targets and versions, never a value; it is where `verify` gets its baseline.

  `secretant cloudflare plan|apply|verify MANIFEST` (feature `cloudflare`) reads another shape: `{"account_id":"A","script":"S","token":"STORE_NAME","secrets":[{"name":"STORE_NAME","var":"WORKER_VAR"}]}`, where `token` names the stored API token.

  A program that stays running and reads secrets itself should read `docs/SERVICE-GUIDE.md` (it is in the crate package under `docs/`, and in the repository; docs.rs does not show it): how `SecretReader` sees later writes, the ways to unlock it without a person, and which error means what.

`secretant --help` lists every command: `init put rotate get list delete retire run backup restore-test restore doctor export import deliver cloudflare`.

## Backups and bundles

Every command here takes the same `--store PATH` and unlock flag as `put` and `get` (for example `--passphrase-env`, with no name after it). `backup` is the one that needs no unlock; `restore-test`, `restore`, `export` and `import` do, and without an unlock flag and no terminal they stop with `no terminal to ask on`. With no `--store`, a command uses the per-user default store (`SECRETANT_STORE`, else the per-user folder).

- `secretant backup DEST` copies the store file (still encrypted; it needs no unlock) and prints `backup written`. `secretant restore-test DEST` opens it, decrypts every version and prints `backup opens: 2 entries, 2 versions` (your counts).
- `backup` and `export` never overwrite: where the destination exists they stop with `a store already exists at that path`. Make the destination's parent directory first, for these and for `restore`; without it they stop with `a file operation failed`.
- `secretant restore BACKUP` puts a backup in place of the store; where a store already exists it refuses (`a store already exists at that path`) unless you pass `--replace`, which keeps the old file as `.prev`. It prints `restored: 2 entries, 2 versions`. The restored file is the backup as it was, so an entry deleted since then is back and the deleted records are those the backup had.
- `secretant export BUNDLE --bundle-passphrase-stdin` writes every entry to a new store file under its own passphrase (the next line of standard input, so the first line unless the store's own unlock flag reads one before it) and prints `exported N entries`. One export leaves two files, `BUNDLE` and `BUNDLE.prev`: the second is the new bundle as it was before the entries went in.
- Without `--bundle-passphrase-stdin`, `export` and `import` ask for the bundle passphrase on the terminal. With no terminal they stop with `no terminal to ask on: use --bundle-passphrase-stdin`.
- `secretant import BUNDLE --bundle-passphrase-stdin` (the same bundle passphrase, on standard input) prints what it would do, one line per name (`new    b (1 versions)`, `exists a (1 versions)`), and writes nothing; add `--apply` to do it. The dry run ends with `dry run: nothing was written; add --apply to import`, and `--apply` then prints `imported: N added, M replaced, K kept`. When a name in the bundle already exists, `--apply` needs `--conflict keep` or `--conflict replace`, or it refuses and changes nothing. `keep` leaves your entry as it is. `replace` adds the bundle's latest value as a new version after your last one (an entry at version 2 goes to version 3, whatever number the bundle had) and keeps your earlier versions. A name that was deleted comes back as one new version after its last one (`b` deleted at version 1 returns as version 2), and its deleted record is removed. The `(2 versions)` on a dry-run line counts what the bundle holds, not what will be added. Import never deletes anything.
- `secretant doctor` takes an unlock flag like the commands above; `--header-only` needs none and skips opening the entries. It prints one line per check, a level (`ok`, `warn` or `FAIL`) and what it found or what to do, and exits 1 if any line is `FAIL`. A new store with only a passphrase gets `warn` lines for having one way to open it and no recovery key.

## Deleting an entry

Deleting removes the entry from the store file, but earlier backups and export bundles still hold the value, restoring an older backup or importing an older bundle brings the entry back, and files already delivered to a target are not touched.

- **The command.** `secretant delete NAME` asks you to type the name back (with no terminal on stdin and stderr, pass `--confirm NAME`), removes every stored version of the entry and prints `NAME deleted (last version N)`. It never prints a value. With no terminal and no `--confirm` it deletes nothing and says `no terminal to confirm on: pass --confirm with the name`; a name that does not match, or an entry that does not exist, also deletes nothing and exits 1.
- **The previous generation.** Each save keeps the file as it was before as `store.json.prev`. After a delete that copy still holds the entry until a later save overwrites it (the file is encrypted, so a text search cannot show this; copy it to its own path and open it as a store to see). Pass `--purge-previous` to `delete` to remove that `.prev` file in the same command; the next save of any kind writes a new `.prev` from the then-current file, which no longer holds the deleted entry.
- **What the store keeps.** A record of the name, its last version number and the time of the delete, never a value. The record is never pruned. `secretant list --deleted` prints each as `NAME deleted (last version N, at T)` with T in Unix seconds.
- **A later `put` of the same name** starts at the last version plus one and removes the record, so a version number is not reused for different data. Restoring an older backup replaces the whole store file, records included.
- **Older releases.** After your first delete the store file says `format` 2, and a release from before delete (such as 0.3.5) stops at open with "the store file has a format this version cannot read" instead of opening it and dropping the record on its next save. The file goes back to `format` 1 only when no record is left: each deleted name has to be put again first, and while any one record remains it says `format` 2.
- **In the library**, `Store::delete` deletes, `FileStore::deleted` lists the records (a `Vec<Tombstone>`, fields `name`, `last_version` and `at`, the time of the delete in Unix seconds) and `FileStore::drop_previous` removes the `.prev` file; a `Store` that cannot delete returns `StoreError::Unsupported`.

## What is in it

- `SecretValue`: no `Display`, `Clone` or `Serialize`, `Debug` shows nothing, wiped on drop.
- `FileStore`: XChaCha20-Poly1305 under a random data key; wraps by passphrase (Argon2id), recovery key and the operating system (Windows DPAPI; macOS Keychain and Linux Secret Service with feature `os-keystore`) each open the same key; atomic writes with one previous generation; owner-only file.
- `SecretReader` (`open`, `get`, `list` for the names): its error type is `ReadError`, with four classes (`NotFound`, `Denied`, `Unreachable`, `TimedOut`), and every call has a timeout, for adapters. An open reader sees later writes.
- Backup, restore, `doctor`, export and import bundles; delivery plan, apply and verify to files and environment files with a ledger of what was placed where.
- The installer step library (`secretant::installer`, `secrets_step`, `place_step`): pre-1.0, **may change in any 0.x release**.
- Cloudflare Worker delivery (feature `cloudflare`): tested against a fake of Cloudflare's documented API, and run once against the live service on 2026-12-26 (the limit below says what that run covered).
- `secretant-mcp` (workspace member `crates/secretant-mcp`, not published): an agent-facing MCP face (stdio, feature `stdio`) with four tools: list names, read the placement ledger, verify a placement, deliver to an approved file. **No tool returns a value**; a test drives every tool and error path with a canary and fails if it reaches a response, a log or the face's own record. `permission-policy` has no provider yet, so the gate is a stand-in: the host config's role, name prefixes and allow-listed directories. **Delivery asks a person per path through a `PlacementApprover`. The Windows Hello one (feature `hello`, `user-request` 0.17's `SecretPlacement` kind, one use per path, requester identity from `with-secret`) is tested with a fake consent channel only and has not been run against a real Hello prompt; the binary built without `hello` refuses every `deliver`.** **Audit trail (feature `audit`, off by default, host option `with_audit_trail`):** each call is also appended to a hash-chained `auditant` trail in a SQLite file, which `AuditTrail::verify` checks end to end. It records the configured role, the tool, the secret's name, the target path and the outcome word, and nothing else: no value (none reaches it), no arguments beyond name and path, and no identity beyond the role. A failed append fails the call. The plain record file is still written. The store crate does not depend on any of this. Design: `docs/DESIGN-VAULT-TOOL.md`.

## The agent face (`secretant-mcp`, not published)

An agent reaches the store through four tools: `list_names`, `ledger_read`, `verify_placement` and `deliver`. None returns a value, and a refused placement carries a fixed `hint` saying what to change. All the status words, with what each means, are in [`crates/secretant-mcp/README.md`](https://github.com/ThinkersJournal/secretant/blob/main/crates/secretant-mcp/README.md).

## What it does not do

- **Cloudflare delivery has had one live run.** On 2026-12-26 `secretant cloudflare plan`, `apply` and `verify` (0.3.12, Windows) ran against one throwaway Worker with dummy values: the secret names were listed, two secrets were written, and one was rotated and sent again. Not run against the live service: reading a value back (Worker secrets are write-only), deleting, any error case (refused token, missing Worker, rate limit, timeout), what else the token is allowed to do, the installer step, other operating systems, any other Worker or Cloudflare resource, or real secrets. Errors are tested against a fake of the documented API only, and CI never calls the live service.
- **No audit.** SecretAnt keeps no record of who read a secret; the delivery ledger records what was placed where, not who asked.
- **OS-bound wraps need Windows, or the `os-keystore` feature.** The Windows wrap (DPAPI) is always in. On macOS (Keychain) and Linux (Secret Service, needs a running session bus and an unlocked keyring) it is behind the off-by-default feature `os-keystore`, tested on real stores in CI; where there is no Secret Service, Linux falls back to a per-user `systemd-creds` credential (needs systemd 256 or newer; `--user`), tested in CI. Passphrase and recovery-key wraps work everywhere.
- **No lock between writers.** An open `FileStore` sees the file as of its open. A save refuses with `StoreError::Changed` when the file was replaced since the handle last read or wrote it; open the store again and repeat the change. The check and the rename are two steps, so two saves at the very same instant can still race: do not hold one store open for writing in two processes.
- **No defence against the same user.** Another program running as you can do what SecretAnt's own read API does (see the limit at the top).
- **The hidden-prompt entry (no echo) is not tested through a real terminal on Windows or WSL.** CI has no terminal; the `--passphrase-stdin` and `--passphrase-env` paths are tested and were run by hand on Windows and WSL, the no-echo prompt was not.
- **Not here yet:** a web interface and remote vaults.
- **The installer modules may change in any 0.x release** (`installer`, `secrets_step`, `place_step`).

**Dependencies.** The default build has **50 packages** on Windows and **49** on Linux and macOS in its normal dependency tree (`cargo tree -e normal --prefix none | sed 's/ .*//' | sort -u | wc -l`)
and no HTTP or TLS crate. Cloudflare Worker delivery is the cargo feature `cloudflare` (off by default; it adds an HTTP client and the TLS stack under it).
A CI job fails if the default tree gains any of those crates; when a number above changes, change it in the same pull request so growth is a visible diff.

Licence: MIT OR Apache-2.0.
