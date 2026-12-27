# Fresh-eyes trial of the README (2026-12-17)

**Method.** A fresh Sonnet agent with no earlier context was given only `README.md` (it may also read `--help` output and compiler errors). `secretant` was a path dependency on a `git archive` of `origin/main` at 7e05c3d (version 0.2.15; the crates.io release is older, so this is not yet the registry repeat). Three tasks: a library program that stores and reads back one secret; the command line (`init`, `put`, `list`, `run`, `deliver`); and one claim from the README about what the tool protects. Builds ran through the shared build slots.

**Results.**

| Task | Outcome |
|---|---|
| Library: create a store, put, read back by name | Worked first time from the "Ten lines" example (41 s build). Not stated in the README then: whether `create` needs the file absent, whether a `put` is saved at once, what `expose()` returns. |
| Command line | `init` as shown needs a terminal and failed from a script; the store path was not named; `put`, `list` and `run` worked as written. `deliver` could not be used: the README gave no manifest example and the agent's six guessed shapes were all answered "the manifest is not valid". |
| A protection claim (a value is never an argument; no value in output) | Held. A canary given as an argument or as a wrong passphrase did not appear in any output, and the store file held no plaintext. |

**Fixed in the README by the PR that records this trial:** the scriptable form of `init`; that `init` prints nothing and what `store.json.prev` is; the default store path on each platform and the `--store` / `SECRETANT_STORE` choices; that `create` needs the file absent, that every `put` is on disk before it returns, and that `expose()` gives bytes; and a worked `deliver` manifest with `plan`, `apply` and `verify`.

**Not fixed here (for the cluster PM):** the manifest error says only "the manifest is not valid", without naming the field. That is a code change (the message must not echo manifest text); and the registry repeat of this trial, after the next publish, which will also show whether the README's `cargo add secretant` form matches the published API.

## Registry repeat: secretant 0.2.18 from crates.io (2026-12-17)

**Method.** A fresh Sonnet agent, README only (read from the registry copy of 0.2.18), `cargo add secretant@0.2.18`, the command-line binary from `cargo install secretant --version 0.2.18`. Tasks: the library example; the command line including `deliver` with the README manifest; the README's advice on a refused save; one "does not do" claim.

| Task | Outcome |
|---|---|
| Library | Worked after one guess (the hidden `tempfile` setup lines); passed first time. |
| Command line | `init`, `put`, `list`, `run` worked. `deliver` worked once the manifest used native Windows paths with existing parent directories; with Git Bash `/c/...` paths `apply` failed with a message that names neither the target nor the cause. |
| Refused save | Worked after guessing: 0.2.18's README says only "open the store again and repeat the change" with no code (the retry example is added after 0.2.18). |
| A "does not do" claim | Held: a value given as an argument is refused; the store and `.prev` hold no plaintext; a wrong passphrase prints no value. No secret appeared in any output other than the delivered files. |

**Compared with the git-archive trial above:** `deliver` is now usable from the README (the first trial could not use it at all), and the manifest error names the field (0.2.18).

**Fixed in the README by the PR that records this repeat:** the bare `secretant init` line now says it needs a terminal; `store.json.prev` appears after the first change, not at `init`; both optional features (`cloudflare`, `os-keystore`) are named; why a value as an argument is refused; native paths and existing parent directories for `deliver`.

**Not fixed here (a code change, for the cluster PM):** the delivery error "a target could not be read or written" does not say which target or why, and `deliver plan` says "create" for a target whose parent directory is missing. Any new wording must name the target and the cause class, never a value.

## Registry repeat: secretant 0.2.28 from crates.io (2026-12-19)

**Method.** A fresh Sonnet agent, README only (the registry copy of 0.2.28), `cargo add secretant@0.2.28`, the binary from `cargo install secretant --version 0.2.28`, native Windows paths. crates.io max version, the tag `v0.2.28` on origin and docs.rs `doc_status` (true) were read by the lane before the trial.

| Task | Outcome |
|---|---|
| Library | Worked first time (the README example with its hidden lines made visible). |
| Command line | `init`, `put`, `list`, `run`, `deliver plan/apply/verify` worked first time. A missing parent directory: `plan` says `blocked: the parent directory of <path> does not exist`, `apply` says the target's parent directory does not exist, nothing is created. (One failure was Git Bash rewriting `/c` in a `cmd /c` argument: not the crate.) |
| Refused save | Worked first time with the README's two-handle example and `put_with_retry`. |
| Service use | Reading and the retry pattern found; not found: whether a reader sees later writes, other `ReadUnlock` variants, which error means what. |
| Protection claims | Held: a canary value appeared in no output, error, `--help`, store file, `.prev` or ledger. (The canary used as an entry *name* is shown by `list`, as designed.) |

**Fixed in the README by the PR that records this repeat:** what each `deliver` word and the exit statuses 0, 1 and 2 mean; the ledger file beside the manifest holds no values; a pointer to `docs/SERVICE-GUIDE.md` (new, answers the three service gaps).

**Fixed afterwards in the same PR:** `put` and `rotate` refuse an empty value (test `an_empty_value_is_refused_by_put_and_rotate_and_changes_nothing`); the README says so, and gives the Git Bash forms of `run` (`cmd //c`, `MSYS_NO_PATHCONV=1`), each run in Git Bash by the lane.

## Registry repeat: secretant 0.3.0 from crates.io (2026-12-19)

**Method.** As for 0.2.28: a fresh Sonnet agent, README only (registry copy of 0.3.0), `cargo add secretant@0.3.0`, `cargo install secretant --version 0.3.0`, Git Bash. crates.io max version (0.3.0), tag `v0.3.0` (peels to 79bee2c) and docs.rs `doc_status` (true) were read by the lane first.

| Task | Outcome |
|---|---|
| Library | Worked (the agent skipped the `tempfile` line and used a fixed directory; compiled and ran). |
| Command line | `init`, `put`, `list`, `rotate`, `run` worked. `cmd /c` in Git Bash opened an interactive `cmd`, as predicted; `cmd //c` and `MSYS_NO_PATHCONV=1` printed the value. The warning was in the Notes list, easy to miss. |
| Empty value | Worked as the README says: `put` and `rotate` with no input or a bare newline print `secretant: the value is empty; nothing was stored`, exit 1; nothing created, the old value kept. |
| `deliver` | Every word and exit status (0, 1, 2) matched the README paragraph (`unchanged`, `loose-permissions`, `unreadable` not exercised). Lines name the secret, not the target. |
| Service pointer | `docs/SERVICE-GUIDE.md` is in the crate package; the README said "in the repository". |
| Protection | Held: the canary appeared in no output, error, help, store, `.prev` or ledger. |

**Fixed in the README by the PR that records this repeat:** the Git Bash note now sits under the first `run` example; the `init` line names `--passphrase-env init` for scripts; the output order is the manifest order; the service guide is said to be in the crate package (docs.rs does not show it); the `secretant-mcp` README link is an absolute URL (that crate is not in the package).

**Not fixed:** `deliver plan` and `verify` lines name the secret, not the target, so three placements of one secret are told apart by order only (a possible output change; for the cluster PM); the README does not say that a rotate to a byte-identical value verifies as `in-sync`.

## `crates/secretant-mcp/README.md` from a checkout (2026-12-20, main c3c64dd)

**Method.** A fresh Sonnet agent, that README only, in the repository checkout; builds through the build slot. **Partial:** the build waited about 30 minutes for a slot and the agent stopped at its 20-minute limit, so tasks 2 to 4 (run the stdio server, read a refusal, check the no-secret claim) were not done. The result below is task 1 only, from reading.

| Task | Outcome |
|---|---|
| What the crate is | Clear: the agent face, four tools, none returns a value, a status table with a fix per word. |
| How to build and run it | Failed: the README gave no build command, no binary name, no mention of stdio, no way to point it at a store, no config, no tool arguments. The title "(not published)" left no way to get it. |
| A refusal | The vocabulary is good; the README shows no sample result, so where `status` and `hint` sit, and whether a refusal is a JSON-RPC error, is not stated. |

**Fixed in the README by this PR:** a "Running it" section: build command with the `stdio` feature, the binary and `--config host.json`, every key of the config with an example, the OS unlock, what a build without `hello` does, and the arguments of the four tools.

**Not fixed:** a sample tool result (needs a run to copy from); `store-error` still says only that the person who runs it must check it; whether `deliver` is idempotent is not stated. **Repeat needed** once a build slot is free: tasks 2 to 4 against the new README.

## Registry repeat: secretant 0.3.5 from crates.io (2026-12-20): not run

**Method.** A fresh Sonnet agent, the registry README of 0.3.5 only. **Blocked:** its two cargo builds (`cargo add` project and `cargo install secretant --version 0.3.5`) waited over 25 minutes in the build-slot queue without starting, so no task (library, command line, `deliver`, a protection claim) produced a result. The 0.3.5 publish itself was read: crates.io max stable 0.3.5 (updated 2026-12-20T04:15Z), tag `v0.3.5` on c3c64dd, docs.rs `doc_status` true. **To repeat** when a slot is free.

From reading alone (unverified): the library example needs a hidden `fn main` wrapper, and `cargo add secretant` is written without a version.

## `crates/secretant-mcp/README.md`, second attempt (2026-12-20, main c3c64dd): reading only

**Method.** A fresh Sonnet agent, that README only, build through the build slot. **Blocked again:** it waited about 100 minutes for a slot and never built, so no run happened. What it could judge by reading, after the "Running it" section existed: the build command, binary name and `--config` flag were enough (task 1 worked from the README alone). Gaps it named: how to create the store the config points at; how the OS unlock is set up; no sample `initialize`, `tools/list` or `tools/call` lines or framing; what `agent_unreadable` means; where `status` and `hint` sit in a result; and `denied` reads as a person's choice although a build without `hello` also gives it. A canary check was not tried (a placement needs a person to approve it).

**Fixed in the README (next PR):** the store must exist with the OS wrap (`secretant --store ... init --add-os`); the ledger and record are created if missing; stdio framing is newline-delimited JSON-RPC; no non-interactive approval; the `denied` row names the missing `hello` build. **Not fixed:** a sample result, and what `agent_unreadable` does (needs the code owner's wording). **Repeat needed** when a slot is free.

## Registry repeat: secretant 0.3.5 from crates.io (2026-12-20, second attempt)

**Method.** A fresh Sonnet agent, the registry README of 0.3.5 only, `cargo install secretant --version 0.3.5` (a slot came at once, 1 min 30 s). **Task 1 (library) not run:** its `cargo init` waited about 90 minutes for a slot; the README example was read only and looked complete.

| Task | Outcome |
|---|---|
| Command line | Worked as written: `init`, `put`, `list`, `get`, `run` (with `MSYS_NO_PATHCONV=1`, as the README says). |
| `deliver` | Worked first time with native paths and an existing parent directory: plan, apply (`placed version 1`), verify (`in-sync`), a second plan `unchanged`, and after a hand edit `drifted`, exit 1, as documented. |
| Protection claims | Held: a value given as an argument was refused (`wrong usage`, exit 2) without echo; 0 canary hits in the store, its `.prev` and the ledger; the canary appeared only in the delivered file. Owner-only permissions were not checked by the agent. |

**Not stated in the README (agent's list):** `put` prints `version 1`; `get` prints no trailing newline; where `--passphrase-env` goes (before the subcommand worked; after it not tried); whether a manifest path may be relative; what `apply` does when the target exists with other content; whether `plan` and `apply` exit non-zero for `blocked`. **Nothing wrong or misleading found.**

## README "Deleting an entry" (2026-12-20, branch lane/secretant-d40)

**Method.** A fresh Sonnet agent, that one README section only, no commands. **Understood correctly:** where the value can still be found (earlier backups, export bundles, delivered files, and `store.json.prev` until overwritten), that a restore or an import of older data brings the entry back, what the store keeps about a deleted name, the format 2 rule and the way back to format 1, and that the command prints no value.
**Unclear, as the agent quoted it:** one comma-spliced opening sentence; "the time" (of what); "never pruned" (what); whether `--purge-previous` belongs to `delete`; "generation" and "the next save"; what "refuse" looks like and which releases are "older"; "no terminal"; what "do the same" covers in the library note.
**Changed:** the section is now a short list (command, previous generation, what the store keeps, a later `put`, older releases, library). The opening sentence is unchanged word for word, as ruled. `--purge-previous` is said to be a flag of `delete`; the time is the time of the delete; "refuse" quotes the message 0.3.5 prints; the library line names each function. **Not stated by the agent's reading and still open:** what `delete` prints with `--purge-previous` or on a mismatch.

## `crates/secretant-mcp/README.md`, run from the checkout (2026-12-20, branch lane/secretant-d40)

**Method.** A fresh Sonnet agent, that README only, build through the slot, Windows, no `hello` build (so no approval could be answered). **Worked as written:** the build; `list_names` over stdio; `bad-path` for a `..` path; `deliver` answering `denied` with the build without `hello`, nothing written, record `asked` then `denied`.
**Failed or wrong, found by the run:** (1) the README's own `host.json` example had `"agent_unreadable": false`, and with it every placement answered `path-not-allowed`; a root is usable only with `true`. (2) `init --add-os` without a terminal needs `--passphrase-stdin`. (3) The sample result showed `no-such-name` from a missing name; `verify_placement` answers `unreadable` and `deliver` asks the person first. (4) `ledger_read`'s shape and an empty `placements` list were not described. (5) The `denied` hint says only that the person declined, so an agent cannot tell a build without `hello`.
**Changed:** the example, the `agent_unreadable` sentence, the `init` command, the sample (now a `missing` row), the `unreadable`, `no-such-name` and `path-not-allowed` rows, and the `ledger_read` shape. **Not changed:** the `denied` hint text (a code change). **Not run:** `placed`, `in-sync`, `store-error`, `io`, `{"error": ...}` and "Delivering twice" (they need a `hello` build and an approval from a person), so that section is written from the code only.

## `secretant delete` run from the README (2026-12-21, main 4d50c24 code, prebuilt binary)

**Method.** A fresh Sonnet agent, the README only, a prebuilt binary, no cargo. **Matched:** `put` twice gave versions 1 and 2; `delete --confirm` printed `gone deleted (last version 2)`, exit 0; `list` and `list --deleted` as described; `--purge-previous` removed `.prev`; a later `put` of the name gave version 3; a wrong `--confirm` and an unknown name each exit 1 with a fixed sentence and delete nothing; `format` 1, then 2 after the delete. Opening a copy of `.prev` as a store listed `gone` and `get gone` returned its value, so the README's claim about `.prev` held.
**Misled:** (1) a text search for the value finds nothing before or after, because the files are encrypted (the positive control failed), so the `.prev` claim can only be checked by opening a copy; (2) "goes back to format 1 when the last record is gone" read as "when that name is put again", but with another record left the file stays format 2 (a second deleted name kept it there); (3) after `--purge-previous` a later save writes a new `.prev`; (4) the time is Unix seconds; (5) the no-terminal-no-`--confirm` case was not stated.
**Changed:** the README says each of these. **Not run:** the typed-name prompt on a terminal, `--purge-previous` with no `.prev`, backup restore, the 0.3.5 refusal (run separately, `docs/DESIGN-DELETE.md`), `format` returning to 1, the library API.

## Backup, restore, export and import against a deleted entry (2026-12-21, README only plus `--help`)

**Method.** A fresh Sonnet agent, the README, a prebuilt binary, no cargo. **Matched:** `backup` and `restore-test` printed their counts; `restore` over a store needed `--replace`, brought the deleted entry back and dropped the deleted record; a dry-run `import` wrote nothing and a failed `--apply` changed nothing; `import --apply --conflict keep` brought the entry back and removed its record; a later `put` gave version 3 (the import made version 2).
**Gap found:** the README only named these four commands. It gave no syntax, no mention of the bundle passphrase (`--bundle-passphrase-stdin`), of `--replace`, or of `--apply` and `--conflict`. **Changed:** a "Backups and bundles" section says each, with the printed lines the run saw. **Not run:** `export` without the bundle passphrase, `import --conflict replace`, `doctor`.

## Second reader of "Backups and bundles" and "Deleting an entry" (2026-12-21)

**Method.** A fresh Sonnet agent, those two sections and the command list line only, prebuilt binary. All six tasks ended in the right state; `restore` over a store refused until `--replace`; `import --apply` refused until `--conflict keep`; the no-terminal delete sentence matched.
**Guessed, then fixed in the README:** `restore`, `restore-test`, `export` and `import` need the unlock flag and `--store` (only `backup` needs none), and without them the "no terminal to ask on" error looks like another problem; `--passphrase-env` takes no name; `import` also reads the bundle passphrase from standard input; what the `import` dry run prints; a bundle written twice keeps a `.prev`. **Not stated by the sections and still open:** how to create a store and put values (the Quick start covers it). **Not run:** the version number and `list --deleted` after the import (the first reader saw both), `--conflict replace`, `--purge-previous`, the typed-name prompt. Side effect: with no `--store` the agent's first `init` made a store in the per-user default folder, which it removed; that default was never printed by the command.

## README "Backups and bundles", checked against a build (2026-12-23, branch lane/secretant-d44)

**Method.** Each new sentence run against a debug build of `main` at 0.3.9 (Windows, passphrase from the environment and from standard input, no terminal). **Matched:** one `export` leaves `bundle` and `bundle.prev`, and the `.prev` opened as a store lists no entries; `export` and `import` without `--bundle-passphrase-stdin` stop with `no terminal to ask on`; with `--passphrase-stdin` the store passphrase is read first and the bundle passphrase second; `--conflict keep` reported `2 kept`; `--conflict replace` reported `2 replaced` and the version count went from 4 to 6; `doctor` printed `ok` and `warn` lines as described, `warn` twice for a passphrase-only store. **Not run:** a `FAIL` line.

## Registry trial: secretant 0.3.9 from crates.io (2026-12-23)

**Install.** `cargo install secretant --version 0.3.9`; `secretant --version` printed `secretant 0.3.9`.
**Scripted sequence** on that binary: `put`, `rotate`, `delete`, `put` again (version continued at 3, then 4 after a delete with `--purge-previous`), `backup`, `restore-test` (`2 entries, 3 versions`), `doctor`, `restore --replace`, `export`, `import` with `keep` and `replace`: all as expected, and no stored value was found in the store, backup or bundle files.
**Fresh reader** (a new Sonnet agent, the 0.3.9 README and the installed binary only). Every command-line task worked. **Contradicted by the binary:** the sentence saying an export bundle keeps a `.prev` "when written again": a second `export` to the same path is refused, and the `.prev` exists after the first. **Had to guess:** what `doctor` needs and prints; how to make a recovery key; that `backup` and `export` refuse an existing destination; that `restore`, `export` and `backup` need the parent directory; what `unreadable` means; `verify` with a missing parent says `missing`; success output of `put`, `restore` and `import`; `run NAME,NAME`. **Changed:** each of these is now stated in the README, and checked against the same binary.

## 2026-12-24: two README sentences checked by hand (Windows, Git Bash)

**Older release and format 2.** `secretant` 0.3.5 and 0.3.9, both installed from crates.io with `cargo install --locked`. 0.3.9 made a store and put `A`; 0.3.5 `list` printed `A`, exit 0. After `delete A --confirm A` with 0.3.9 the file said `"format": 2`, and 0.3.5 `list` printed `secretant: the store file has a format this version cannot read; use a newer version of SecretAnt`, exit 1.

**Git Bash rewrite.** With 0.3.9, `run API_TOKEN -- cmd /c "echo %API_TOKEN%"` opened an interactive `cmd`; `cmd //c`, `MSYS_NO_PATHCONV=1` with `cmd /c`, and `sh -c 'echo $API_TOKEN'` each printed the value.

## 2026-12-24: library only, 0.3.9 from crates.io

**Method.** A fresh Sonnet agent wrote a program from the 0.3.9 README alone: create, two `put`s, `delete`, list the records, read with `SecretReader`, retry a refused save. Its build waited about 3 hours for a shared build slot and it stopped; the lane then compiled and ran the program unchanged (a further 36 minutes of waiting).

**Result.** Compiled and ran on the first try: the deleted record showed `DROP`, last version 1; `get` of the deleted name was `NotFound`; the second handle's save was refused with `Changed` and the retry worked; the already-open reader saw the later write.

**Had to guess** (each guess was right): the signatures of `delete` and `deleted`; the record type and its fields; the reader's error type and list method; whether an open reader sees later writes; what `put` and `list` return; that `Store` has to be imported. **Also read as wrong:** "the two lines starting `# `" where the example has four. **Changed:** the record's type and fields, the reader's error type, list method and sight of later writes, and the line count.

## 2026-12-26: published versions, and a reader round on the command line

**Published versions.** A scratch crate per published `secretant` version (0.0.0, 0.0.2, 0.1.5, 0.2.1, 0.2.4, 0.2.6, 0.2.18, 0.2.28, 0.3.0, 0.3.5, 0.3.9; newest 0.3.9), each pinned with `=` from crates.io: `cargo check` exit 0 for every one, and for the control `serde =1.0.230`.

**Reader round.** A fresh Sonnet agent with only `README.md` and a binary built from `a186243` (not published) ran the command-line tasks; nothing needing a terminal, the library, `cloudflare` or `secretant-mcp` was tried, and only on Windows. **Contradicted, verified:** `--passphrase-env NAME` in one note: with a name the command exits 2 and creates no store. **Had to guess, then stated:** `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path (verified); which lines make `deliver plan` exit 1. **Left as they are:** how long an unlock takes (the trial used a debug build), relative paths in a manifest, the output of `import --apply`.

## 2026-12-27: README at `c41fa21`, command line, with the new settings

**Method.** A fresh Sonnet agent with only `README.md`, `--help` and a release binary built from `c41fa21` (not published), Windows, no terminal, dummy values. Not a registry trial: the newest release, 0.3.9, was tried on 2026-12-23 and 2026-12-24 and has none of these settings. Not tried: the library, anything needing a terminal, `cloudflare`, `secretant-mcp`.

**Result.** The five tasks (versions and `run`; rotation warnings and `retire`; the delivery limit; the keywrap limit; delete, backup, restore, export, import) worked from the README. **Contradicted:** none. **Failed:** none. **Unclear, then stated:** a bundle made earlier also keeps retired values; a dry-run `import` line counts the bundle's versions; a set but empty delivery limit allows nothing; a retired version answers `no such entry`. **Guessed (right), then stated:** the separator in `SECRETANT_DELIVERY_TARGETS`.
