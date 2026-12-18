# Using SecretAnt from a long-running service

For a program that stays up (a web server, a worker) and needs secrets from a SecretAnt store. Everything here is in the library; nothing needs the command line. The one limit that frames all of it: another program running as the same user can do whatever the service can (README, "What it does not do").

## Reading

Use `SecretReader`. `SecretReader::open(config)` checks once that the store opens with your `ReadConfig` (path, unlock, timeout) and keeps the config, not the opened store. Every `get(name)` and `list()` reads the file afresh, so a secret that was rotated is seen on the next `get`; there is no cache to expire and none to clear.

- Unlock without a person: `ReadUnlock::Os` (the key is wrapped to the OS user: DPAPI on Windows; macOS Keychain and Linux Secret Service need the `os-keystore` feature). Add it once with `FileStore::add_os_wrap` from a session where the passphrase is known. `ReadUnlock::Passphrase` and `Recovery` need the text in the service's own memory, so prefer the OS wrap.
- Errors are classes, never store text: `NotFound` (no such name), `Denied` (wrong unlock or user), `Unreachable` (missing, unreadable or damaged file), `TimedOut` (the call outlived `timeout`; its worker is abandoned and wipes any value it held when it finishes). `Unreachable` is worth one retry after a short pause; `Denied` and `NotFound` are not.
- Since 0.2.26 a save replaces the store file in one rename, so a read that runs while another program saves sees the old file or the new one, never an absent file. On 0.2.18 and earlier a read in that instant could find no file and report `Unreachable`.

## Writing

A `FileStore` handle sees the file as of the moment it was opened, and a save is refused with `StoreError::Changed` when the file is no longer the image that handle last read or wrote. So:

- Do not keep one handle open for writing across a long idle. Open, change, drop.
- Treat `Changed` as "open again and repeat", with a bound. The README has a worked, tested `put_with_retry` (three tries, a fresh `FileStore::open` each time).
- `Changed` catches a stale handle, not two saves at the very same instant: there is no lock between writers. If two programs write the same store routinely, give them different entries and let one of them own the rotation, or serialise the writes yourself.
- Every `put` reaches the disk before it returns, and the previous generation stays beside the store as `<store>.prev` (the same encrypted file, as safe to keep as the store).

## Placing a secret in a file

Use the delivery API (`plan`, `apply`, `verify`), not your own write: it writes owner-only, reads the file back, records what was placed where, and reports drift without showing a value. Target paths must be native paths for the system (on Windows `C:/app/token`, not a Git Bash `/c/...` path) with an existing parent directory; a missing parent is reported by `plan` (`blocked`) and by `apply` in the same words.

## What not to do

- Do not log or format a `SecretValue`: its `Debug` prints a fixed word, it has no `Display`, `Clone` or `Serialize`, and `expose()` is the one place a value becomes bytes.
- Do not run the delivery step as a different user than the one that will read the file.
