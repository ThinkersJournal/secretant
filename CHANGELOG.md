# Changelog

## [0.3.15] — deliver says blocked for an entry that cannot be read; clearer messages and README; rpassword 8.0.0, keyring-core 1.1.1

`deliver plan` and `secretant::plan` say `blocked` for a placement whose entry is described but cannot be read. With no terminal for the bundle passphrase, `export` and `import` now name `--bundle-passphrase-stdin`. In a build without the `hello` feature, `secretant-mcp`'s `denied` hint now says so and names the features to build with. `doctor` names the entries due for rotation when `SECRETANT_ROTATE_BY_DAYS` is set. `SECRETANT_KEYWRAP_METHODS` limits which wraps `init` may make. `SECRETANT_EGRESS_ALLOW` limits the hosts `secretant cloudflare` may call. `rpassword` moves to 8.0.0 and `keyring-core` to 1.1.1. The lockfile takes the newest compatible indirect dependencies.

Cloudflare delivery has had its first live run (one throwaway Worker, dummy values), and the README and roadmap say what that run did and did not cover.

`secretant-mcp` reports its name, `secretant-mcp`, and its version in the MCP `serverInfo`.

`README.md` gives the line form of `blocked` and `failed`, says that `--passphrase-env` takes no name and reads `SECRETANT_PASSPHRASE`, that `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path, and that `deliver plan` exits 1 only for `blocked`. `docs/CLAIMS.md` lists the README's claims with the test, CI job or hand check that holds each, and `tests/readme_more_claims.rs` and `crates/secretant-mcp/tests/readme_more_claims.rs` add tests.

In 0.3.13 the README said to give the passphrase with `--passphrase-env NAME`; that was incorrect; it now says that `--passphrase-env` takes no name and reads `SECRETANT_PASSPHRASE`.

In 0.3.13 the README said `cargo add` may print a `Features:` list of `cloudflare` and `os-keystore`; that was incorrect; it now says that the list also shows `test-base-url`, which is for this crate's own tests.

In 0.3.5 through 0.3.13 the README gave every `deliver` line as `NAME word: TARGET`; that was incorrect for `blocked` and `failed` lines, which also say why; it now says so.

## [0.3.14] — fixed

Doc comments and `--help` text describe what `deliver`, the Cloudflare send, the place plan, import and `delete`
do. New tests in `tests/rustdoc_claims.rs`.

A ledger write that fails now leaves the loaded `Ledger` as it was. The messages for a target or ledger that
cannot be read or written, and for a plan that no longer holds, now say which.

In 0.1.5 through 0.3.13 the docs said that a failed placement or Cloudflare send leaves the target or every secret as it was; that was incorrect when the ledger could not be written after the write, because the new value is then already in place, or when Cloudflare did not confirm a request it had received.

In 0.1.5 through 0.3.13 the docs of `cf::apply` and `cf::verify` spoke of a secret older than the store's latest version; that was incorrect; they now say the version last sent is not the store's latest.

In 0.1.5 through 0.3.13 the docs of `State::Drifted` said the target holds no version the ledger placed; that was incorrect; they now say it holds neither the latest value nor the version the ledger last placed there.

In 0.1.5 through 0.3.13 the docs of the place plan said a changed target or store refuses it; that was incorrect; they now say a changed placement state refuses it.

In 0.3.9 through 0.3.13 the docs of `apply_import` and `ImportReport::added` said added names come with all their versions; that was incorrect; they now say a name deleted here comes back as one new version.

In 0.3.9 through 0.3.13 the `delete` help said "a person only"; that was incorrect; it now says the name is typed back or given with `--confirm`.

In 0.1.5 through 0.3.13 the docs said the installer's Secrets step asks for the secrets; that was incorrect; they now say it stores what the caller gives or asks to have generated.

In 0.1.5 through 0.3.13 the docs said that `plan` and `plan_place` read nothing; that was incorrect; they now say they write nothing, and `plan_place` that it reads the store and the targets.

In 0.1.5 through 0.3.13 the docs of `SecretRequest::rotate` named `false` as its default; that was incorrect, the field has none; they now say `false` keeps an existing name.

In 0.2.1 through 0.3.13 the docs called the OS-bound wrap Windows only; that was incorrect, macOS and Linux have it with the `os-keystore` feature; they now point to `FileStore::add_os_wrap`.

## [0.3.13] — README: the default build's package count is given per platform

The default build has 50 packages in its normal dependency tree on Windows and 49 on Linux and macOS, and `README.md` now says both. `tests/readme_claims.rs` checks those numbers and more of the README's sentences about `init`, the recovery key, `.prev`, empty values, `restore-test`, `import` and the crate package. The README names the library types a first reader had to guess. `secretant-mcp` moves to `rmcp` 3.17.0 and `tokio` 1.55.0.

## [0.3.12] — deliver: plan says blocked for an entry that is not in the store, verify says version-gone

`deliver plan` prints `blocked`, with the reason, for a placement whose entry is not in the store (`secretant::plan` returns `Action::Blocked`). Every `blocked` and `failed` line has the form `NAME word: reason: TARGET`, and an env-file target ends with the variable in brackets. `verify` reports `version-gone` (`secretant::State::VersionGone`) when a target differs from the latest value and the version the ledger placed there is no longer in the store. Earlier versions, including the published 0.3.9, reported `update` for a deleted entry and `drifted` for a version no longer in the store; those lines now say `blocked` and `version-gone`.

## [0.3.11] — deps: redactant 0.1.25, auditant 0.7.1

`secretant` and `secretant-mcp` require `redactant` 0.1.25. `secretant-mcp` requires `auditant` 0.7.1.

## [0.3.10] — README: export, import --conflict replace, doctor, recovery key

The README now says that one export leaves `BUNDLE` and `BUNDLE.prev`, what to do when `export` or `import` has no terminal for the bundle passphrase, what `--conflict keep` and `--conflict replace` do to version numbers, what `doctor` needs and prints, how to make a recovery key, which commands refuse an existing destination or need its directory, what `unreadable` means, and what `put`, `get` and `restore` print.

## [0.3.9] — Fixed

`restore`, `restore-test` and `doctor` read each kept version of an entry, also when the first kept version is above 1 because the name was deleted and stored again. `tests/delete.rs` runs the backup, restore and doctor readers after delete, repeated delete, delete of every entry, a later put, restore, export and import, and checks each time that a changed byte is refused.

## [0.3.8] — README for delete, backups and bundles; mutation record for delete

The README says what `secretant delete` leaves behind and how `restore`, `export` and `import` are called, each checked by a reader who had only the README and then by a run. The refusal sentences of `delete` are asserted by text, `FileStore::drop_previous` reports a `.prev` that cannot be removed (tested, and the mutant is now caught), and `docs/MUTATION-RECORD.md` lists the delete and changed functions by name.

## [0.3.7] — Added `Store::delete`

A person can delete an entry: `secretant delete NAME` (the name typed back, or `--confirm NAME` with no terminal; `--purge-previous` also removes `store.json.prev`) removes every version and prints no value; `secretant list --deleted` prints the name, last version and time that the store keeps in place of it. `Store::delete` is a default method returning `StoreError::Unsupported`, so existing `Store` implementations are unchanged; `FileStore` implements it and adds `deleted()` and `drop_previous()`. A later `put` of a deleted name continues after its last version, so a version number is never reused; an import of a deleted name adds one new version after it. While a deleted name is recorded the file says `format` 2 and a reader from before this release refuses it (it goes back to format 1 when the last record is gone); a store that never deleted stays format 1 (`docs/FORMAT.md`, `UPGRADING.md`). `secretant-mcp` has no delete tool. Tests: `tests/delete.rs`, `tests/cli.rs`, `tests/flipped_bytes.rs`; the design is `docs/DESIGN-DELETE.md`. `secretant-mcp` also takes auditant 0.5.0 and its README says how to build, configure and call it.

## [0.3.6] — tests and docs

New tests: `tests/cli.rs` loosens a delivered file by hand and checks that `secretant deliver verify` prints `loose-permissions` (exit 1, no value) and that `apply` repairs it; `tests/flipped_bytes.rs` changes one byte at every position of a store file, and of a backup through `check_backup` and `restore`, and requires the change to be refused (a refused restore leaves no file) or to leave the contents as they were. CI now also runs the build and test job on macos-latest. The ROADMAP status and row 13 match what CI runs (`.github/workflows/ci.yml`).

## [0.3.5] — dependency update

Takes configurant 0.15.0. SecretAnt reads configuration only through `Loader` and `Schema` in `tests/own_schema.rs`, so no call site changed; `cargo check --all-targets` and the `own_schema` tests pass.

## [0.3.4] — Added

Updated configurant, serde_json and rmcp to their latest versions. The `secretant cloudflare` command can now be tested end to end against a fake API on this machine through a test-only feature, `test-base-url`: it is off by default, is not part of any install line, and accepts only an `http` address on localhost, so the API token cannot be sent anywhere else. New tests for the redacted debug text of the read handles and for the prompt's refusal without a terminal; mutation record extended to `read`, `value`, `prompt` and the installer files.

## [0.3.3] — deliver plan, apply and verify name the target on every line

Each line of `secretant deliver plan`, `apply` and `verify` now reads `NAME word: TARGET` (an environment file's target ends with its variable in brackets), so placements of one secret in several files can be told apart; before, only blocked and failed lines named the target. A line still starts with the name and the word. No value is ever in a line (the canary test covers plan, apply and verify). README and UPGRADING say so.

## [0.3.2] — README: Git Bash note by the run example, the manifest order of deliver lines, where the service guide is

From a registry trial of 0.3.0 (`docs/FRESH-EYES-TRIAL.md`): the Git Bash `cmd //c` note sits under the first `run` example; `deliver` lines are said to be in manifest order; `docs/SERVICE-GUIDE.md` is said to be in the crate package; the `init` line shows the scripted form; the `secretant-mcp` README link is absolute.

## [0.3.1] — CI measures the OS key wrap mutants on runners where the key store answers

A new workflow, `os-store-mutants.yml` (manual, and when the file itself changes; not a required check), runs cargo-mutants at `--jobs 1` over the macOS Keychain, Linux Secret Service and systemd-creds wrap code, with the key store required rather than skipped, so a survivor there is a real survivor. HANDOFF refreshed for 0.3.0.

## [0.3.0] — tests for what cargo-mutants missed in the command line; updated auditant to 0.4.8; put and rotate refuse an empty value

**Breaking:** `secretant put` and `secretant rotate` refuse an empty value (exit 1); the library API is unchanged.

The `secretant` binary's words and messages now come from small functions with unit tests (the store path rules, the doctor tags, the names `run` accepts, every plan and verify word, every delivery and Cloudflare error sentence), where a `--jobs 1` run of cargo-mutants had found 31 of 88 changes to `src/main.rs` unnoticed. The results of both runs are in `docs/MUTATION-RECORD.md`. `secretant-mcp` (feature `audit`) uses auditant 0.4.8, and CI now runs clippy over `secretant-mcp` and its tests.

`secretant put` and `secretant rotate` now refuse an empty value (nothing on standard input, or only a line break): they print `secretant: the value is empty; nothing was stored` and exit 1, and the store is not changed. A script that stored an empty secret on purpose now fails at that step; the command line has no way to store an empty value (the library's `put` still accepts one). The README now says what every `deliver` word and exit status means, names the ledger file, gives the Git Bash forms of `run` (`cmd //c`, `MSYS_NO_PATHCONV=1`) and points services to `docs/SERVICE-GUIDE.md`. UPGRADING has the entry.

## [0.2.28] — a guide for long-running services; the notes for 0.2.26 say "atomic replace on save"

`docs/SERVICE-GUIDE.md`: how a service reads (`SecretReader`, fresh on every call, unlock with the OS wrap), writes (open, change, drop; retry `StoreError::Changed` with a bound; no lock between writers) and places a secret in a file, each point checked against `src/read.rs` and `src/store.rs`. The 0.2.26 notes now describe the save change as an atomic replace on save and no more; the 0.2.27 notes lose a sentence that described a message by what it lacked. ROADMAP status and "Who is waiting" brought to the present (rows 1 to 11 done, 12 to 14 follow-ups); HANDOFF rewritten.

## [0.2.27] — a refused placement now says what to change; the secretant-mcp mutation survivors are tested

A refused placement now says what to change, so an agent given a Windows 8.3 short-name path (`RUNNER~1`, `PROGRA~1`) learns the fix. Each non-success placement result now carries a fixed `hint` sentence from a table (never built from the request, the path or the store), the `deliver` tool description names the path rule, and `crates/secretant-mcp/README.md` lists all 20 status words in one table. Hand-run with a short-name path: `"status":"bad-path"` with its hint; the same file by its long path: `placed`. Tests: `tests/status_words.rs` (every word has a README row and a hint, a refusal carries it, a success does not).

The 22 `secretant-mcp` survivors from the `--jobs 1` run are triaged in `docs/MUTATION-RECORD.md`: tests for `stale`, `drifted`, `store-error`, the audit chain failing on a changed record, every calendar day 1970 to 2400, the name-length boundary, the UNC prefix, the tool schemas and the server instructions, and `identity_error`; two equivalents named with their reasons (197 mutants: 176 caught, 18 unviable, 2 equivalent, 1 not compiled in that run and caught in another). CI also runs the `hello` tests (a fake consent channel, no person needed) and the binary built without `hello`, which must deny every delivery.

## [0.2.26] — atomic replace on save; CI now tests secretant-mcp

A save now replaces the store file with one rename (atomic replace on save): the current file is first copied to `.prev`, then the new file is moved over the live path, so a reader opens either the old file or the new one. On Windows `fs::rename` over an existing file replaces it (MoveFileEx with replace); the new test `a_reader_never_finds_the_file_absent_or_unreadable_while_another_handle_saves` ran on Windows: one handle saves 60 times while another opens the store in a loop, every open succeeds, and the loop is shown to have run. Same `.prev`, same owner-only permissions, same `Changed` refusal.

CI never ran `secretant-mcp`: the root-only `cargo test` reaches one of the workspace's two crates. A step now runs `cargo test -p secretant-mcp --features stdio,audit` (36 tests). It exposed a failing test, `nothing_the_server_writes_names_a_value`: rmcp's own invalid-parameters error (-32602) quotes the client's own typed text. The test now allows exactly that (code -32602, detail starting "invalid type:", text only in `data.detail`) and the method-not-found echo, and still fails on a stored value in any error; four hand mutations of the allowance and two should-panic tests show it. On the Windows runner 11 of its tests failed for a reason in the tests, not the code: `TEMP` there is an 8.3 short name (`RUNNER~1`) and the face, by design, refuses a short-name path. The tests now build their paths from the canonical temp directory (`tests/common`); with `TEMP` set to a short-name directory here, the old tests fail the same 11 and the new ones pass. The `hello` tests use a fake consent channel; 0.2.27 adds them to CI.

`docs/MUTATION-RECORD.md`: every earlier run repeated at `--jobs 1` after a shared target directory gave a wrong result on Linux; Windows results unchanged, Linux changed by one old-caught/new-missed and five old-missed/new-caught (named in the record); `secretant-mcp` 136 caught, 22 missed, 18 unviable.

## [0.2.25] — Tests for the Cloudflare delivery and its mutation record

`cargo mutants` on `src/cloudflare.rs`, run with its integration tests, missed 6 of 55 mutants; four new tests catch them all (error sentences, the ledger key, the bulk limit, tokens that cannot be a header). `docs/MUTATION-RECORD.md` records the runs. Tests and docs only; no behaviour change.

## [0.2.24] — Tests for the store file and a mutation record for it

`cargo mutants` on `src/store.rs` (default features, Windows) missed 100 of 293 mutants; new tests catch 30 of them, 66 more are in code behind a `cfg` that build does not compile, and the last 4 are equivalent mutants, all named in `docs/MUTATION-RECORD.md`. Tests and docs only; no behaviour change.

## [0.2.23] — Tests for the doctor checks

`cargo mutants` on `src/maintain.rs` missed 7 of 22 mutants (the key-derivation floor and a store with no wraps); two new tests catch them all, and `docs/MUTATION-RECORD.md` records both runs. Tests and docs only; no behaviour change.

## [0.2.22] — Tests for the delivery ledger and errors, and a mutation record

`cargo mutants` on `src/deliver.rs` missed 22 of 106 mutants; new unit tests catch 20 of them, and `docs/MUTATION-RECORD.md` names the 2 left and why they cannot be told apart. Tests and docs only; no behaviour change.

## [0.2.21] — CI

The `deny` job's cargo-deny action is repinned to the fix that restores the Docker action's `--all-features` default (coderipper 0.52.7); the job name, the checks and `deny.toml` are unchanged.

## [0.2.20] — Delivery says which target failed and why; plan no longer says create for an unwritable target

`secretant deliver` now prints the target path after a failure, says "the target's parent directory does not exist" when that is the cause, and `plan` reports such a placement as `blocked` (exit 1) instead of `create`, so plan and apply agree. On Windows a Git Bash style path such as `/c/Users/...` in a manifest is named as the problem. `Action` gains `Blocked` and `DeliverError` gains `ParentMissing` (both `#[non_exhaustive]`). Behaviour change: `deliver plan` now exits 1 when a placement is blocked (it exited 0 before), so a script that ran `plan` and trusted exit 0 sees the failure earlier. No value is ever printed.

The README also now says that `init` needs a terminal (with the scriptable form beside it), when `store.json.prev` appears, which optional features exist, why a value as an argument is refused, and that `deliver` targets need native paths and existing parent directories; `docs/FRESH-EYES-TRIAL.md` records the repeat of the trial against the published 0.2.18.

## [0.2.19] — Docs: retry example, writers and delete decisions, upgrade notes

The README shows a bounded retry on `StoreError::Changed` that runs as a doctest. `docs/DESIGN.md` records how several programs share a store file and that v1 has no delete. `UPGRADING.md` lists what changes from 0.2.6 to 0.2.18. Docs only; no behaviour change.

## [0.2.18] — A bad deliver or cloudflare manifest says which field is wrong

`secretant deliver` and `secretant cloudflare` no longer answer "the manifest is not valid" for every problem: the message now says the JSON is malformed (with line and column), or which list or field is missing or has the wrong type (for example `placements[0] needs "name"`). The sentence is built from field names and list positions only, so a value placed in the wrong field is never echoed. `tests/cli.rs` covers nine bad manifests and checks that the README manifest example is a working manifest.

## [0.2.17] — README first-run notes and a worked deliver manifest; configurant 0.14.1

The README now says how to run `init` without a terminal, where the store file lives, what a put and `expose()` do, and shows a complete `deliver` manifest. `docs/FRESH-EYES-TRIAL.md` records the fresh-eyes trial that found these gaps. The `configurant` dev-dependency moves to 0.14.1; `tests/own_schema.rs` still passes.

## [0.2.16] — Docs refreshed

ROADMAP row 11 is brought up to date. Docs only; no behaviour change.

## [0.2.15] — A save from an out-of-date FileStore handle is refused

`FileStore` remembers the file image it last read or wrote, and a save now returns the new `StoreError::Changed` when the file on disk is a different image: nothing is written and the caller reopens the store and repeats the change. `StoreError` is `#[non_exhaustive]`, so the new variant is not a breaking change; `ReadError` maps it to `Unreachable`. The check and the rename are two steps, so two saves at the very same instant can still race (stated in the README). `tests/two_writers.rs` covers the refusal, the retry and repeated writes by one handle.

## [0.2.14] — with-secret, user-request and lane-state at their latest

`secretant-mcp` now uses `with-secret` 0.19.3, `user-request` 0.19.3 and `lane-state` 0.39.5, so the whole workspace is on the newest published versions and only one `lane-state` is built. No behaviour change.

## [0.2.13] — Agent-facing tool can keep a tamper-evident audit trail

`secretant-mcp` gains an off-by-default `audit` feature: `HostConfig::with_audit_trail` also appends every tool call (role, tool, name, target, outcome word) to a hash-chained `auditant` 0.3.1 trail in a SQLite file, and `AuditTrail::verify` checks the chain. `crates/secretant-mcp/tests/audit_trail.rs` verifies the chain and scans the trail files for the planted value in four forms (the same scan finds it in the delivered file). The store crate does not depend on it.

## [0.2.12] — Dependencies refreshed to their latest versions

`windows-sys` 0.101, `configurant` (dev) 0.12.2, `rmcp` 3.15.0, `with-secret` and `user-request` 0.18, `clap`, `getrandom`, `serde`, `zeroize`, `tokio` and the keyring store crates updated. `lane-state` stays at 0.36 because `with-secret` 0.18 requires it. `cargo check --workspace --all-targets --all-features` passes on Windows; the other targets are left to CI. No behaviour change.

## [0.2.11] — CI

The `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (cargo-deny 0.20.2, SHA-256 checked, no Docker Hub pull, which throttles) instead of the EmbarkStudios Docker image. The job name, the checks and `deny.toml` are unchanged.

— lane: coderipper

## [0.2.10] — Docs trimmed

Two documents trimmed; no behaviour change. Docs only.

## [0.2.9] — Hub card example fits the 10-line limit

`examples/quickstart.rs` is rewritten so `easyants-card.toml` points `example_lines` at a 10-line range (`use`, `fn main`, an assert), and `tests/card_example.rs` now fails when the range is longer than 10 lines.

## [0.2.8] — Test that SecretValue is wiped when freed; design note for run_with_secret

`tests/wipe_on_drop.rs` observes the wipe: a counting global allocator reads one distinctively sized buffer as it is freed, with a plain `Vec` of the same size as the positive control; replacing the wrapped secret with a plain `Vec` makes it fail. `docs/DESIGN-RUN-WITH-SECRET.md` is a no-code proposal for slice 2 of the vault tool. A tracked sweep note moved out of the repository, and the portfolio CI workflow is pinned to coderipper 0.52.4.

## [0.2.7] — Hub card example is the whole runnable file

`easyants-card.toml` now points `example_lines` at all of `examples/quickstart.rs` (with its `use` and `fn main`), the install snippet no longer pins a version, and `tests/card_example.rs` reads the card and runs the example. `serde_json` is updated to 1.0.157 and the portfolio CI workflow is pinned to coderipper 0.52.2.

## [0.2.6] — CI: portfolio workflow pinned to coderipper 0.48.1

The advisory `portfolio` job in `.github/workflows/ci.yml` calls `ciresnave/coderipper/.github/workflows/portfolio.yml` at `467fd259d6d062cba4c5683d310f1a6f2b66e763` (coderipper 0.48.1). CI only; not breaking.

## [0.2.5] — Added

`Ledger::entries()`: read what was placed where (names, target descriptions, version numbers; never a value). New workspace member `secretant-mcp`: the agent-facing vault tool's core (list names, read the placement ledger, verify and deliver placements behind a per-path approval, an allow-list, a role prefix scope and its own who-asked-what record). No tool returns a value; `tests/no_value.rs` drives every tool and error path with a canary and fails if the canary or its base64, hex or URL forms reach a response, a log line or the record. The MCP transport is not in this change. The MCP stdio shim (`serve`, feature `stdio`, rmcp 3.11 pinned, one file) was planned on mcpant's backend feature; crates.io has only the 0.0.0 placeholder, so rmcp is used directly and the swap stays one file. `tests/wire.rs` drives the real server with well-formed and malformed JSON-RPC and finds no stored value in any byte it writes (rmcp repeats an unknown method name in its own method-not-found error; that client-typed text is the one allowed echo).

## [0.2.4] — README and help text match the CLI (claim-to-command audit)

Every command the README and `docs/DESIGN.md` show was run against `target/debug/secretant` built at `287e5ed` (0.2.3): `init`, `put`, `get` (with `--version`), `rotate` (and its refusal of a missing name), `list`, `run` (one and two names; the child sees no `SECRETANT_PASSPHRASE`), `backup`, `restore-test`, `restore` (refused without `--replace`), `doctor` (and `--header-only`), `export`, `import` (dry run, refused conflict, `--conflict replace`), `deliver plan|apply|verify` (including a drifted file), `--os` and `init --add-os` on Windows, wrong passphrase and wrong recovery key, and no-terminal refusals. `cloudflare` was read, not run (no live service). The no-echo prompt and the macOS and Linux paths were read, not run. Fixes: `--os` help said Windows only; `restore` help did not say `--replace` is needed over an existing store; the README's version paragraph described 0.2.1 only and now names 0.2.2 and 0.2.3. The 50-package default tree was re-measured (50, no HTTP or TLS crate; 4 with `cloudflare`).

— lane: secretant

## [0.2.3] — Linux falls back to a per-user systemd-creds OS wrap (row 9 slice 3)

With the `os-keystore` feature on Linux, `FileStore::add_os_wrap` now tries the Secret Service first and, if that fails, a per-user `systemd-creds` credential (`systemd-creds --user encrypt`, needs systemd 256 or newer). The wrap kind is `os-systemd-creds`; `Unlock::Os` opens it. The data key goes to `systemd-creds` over stdin and comes back over stdout, never through argv or a file. `src/store.rs::systemd_creds_wrap_round_trips_and_a_damaged_blob_does_not_open` runs in the `systemd-creds` job of `.github/workflows/os-store-probe.yml` on ubuntu-latest with `SECRETANT_SYSTEMD_CREDS_REQUIRED=1`; elsewhere it skips loudly. `docs/FORMAT.md` lists the `os-keystore` and `os-systemd-creds` kinds.

## [0.2.2] — the installer and command line offer the OS wrap on macOS and Linux (row 9 slice 2)

`secretant::OS_WRAP_SUPPORTED` says whether this build can make an OS-bound wrap (Windows always; macOS and Linux with the `os-keystore` feature). `installer::plan_store` refuses an OS wrap only where it is false, instead of everywhere but Windows, so `secretant init --add-os`, `--os` and the installer's `os_wrap` work on a Keychain or Secret Service. `tests/installer.rs::the_os_bound_wrap_is_added_when_asked` runs on Windows and, in `.github/workflows/os-store-probe.yml`, on macos-latest and ubuntu-latest with `SECRETANT_OS_WRAP_REQUIRED=1`; elsewhere it skips loudly. The README now states the 0.2.0 Breaking change (minimum Rust 1.95) and the `os-keystore` feature. The `systemd-creds` wrap is not started. README claim-to-command audit (run at this commit): the `put`, `list` and `run` lines were executed and print what the README says; the README now shows the `SECRETANT_PASSPHRASE` export that `--passphrase-env` needs, no longer says OS wraps are Windows-only, and says "any 0.x release" instead of "0.2". The README's `--help` command list matches `secretant --help`; the 50-package count was re-measured (50).
 LICENSE-APACHE now carries the canonical Apache License 2.0 text (the earlier copy was not text-identical); the licence is unchanged: MIT OR Apache-2.0.

## [0.2.1] — EasyAnts card and a runnable quickstart example

Adds `easyants-card.toml` (status `ready`, read by the EasyAnts hub per its `docs/CARD-FORMAT.md` @12844fd) and `examples/quickstart.rs`, the seven-line excerpt the card shows: create a store, put a secret, read it back through `SecretReader`, assert the value. Cargo builds it with `--all-targets` in CI and it was run locally (exits 0). The card makes no claim about the macOS and Linux key wraps. No library change.

## [0.2.0] — **BREAKING**: minimum Rust version 1.95; own ConfigurAnt schema and cycle check (row 10); macOS Keychain and Linux Secret Service key wraps (row 9 slice 1)

Adds `configurant.toml`, SecretAnt's own ConfigurAnt schema, for the two settings that exist today: `store.path` (`SECRETANT_STORE`, `--store`) and the secret `unlock.passphrase` (`SECRETANT_PASSPHRASE`). `tests/own_schema.rs` parses it with `configurant` 0.7.2 (a dev-dependency from crates.io), refuses any `source = "secretant:..."` entry (SecretAnt must not ask itself for the key it starts with, `docs/DESIGN.md` section 6.3) with a negative control that the check fires, and checks a canary passphrase appears neither in the help text nor in the loaded configuration's `Debug`, with a positive control that it was supplied. `tools/stamp-extra.txt` keeps the schema's `version` current at stamping. No runtime change. The minimum Rust version rises from 1.88 to 1.95 because `configurant` 0.7.2 requires it (permitted by CireSnave 2026-10-08); the CI job "Builds on the declared minimum Rust version" reads it from `Cargo.toml` and checks it. New off-by-default feature `os-keystore`: `FileStore::add_os_wrap` and `Unlock::Os` now work on macOS (Keychain) and Linux (Secret Service, via the `dbus-secret-service-keyring-store` crate, with libdbus built in) as well as Windows (DPAPI). The store file holds only a random item name (wrap kind `os-keystore`); the data key lives in the OS store. Tested in `.github/workflows/os-store-probe.yml` on a real Keychain and gnome-keyring (`SECRETANT_OS_WRAP_REQUIRED=1` makes a missing key store a failure there; elsewhere the test skips loudly). The zbus-based store was rejected: it pulls RUSTSEC-2026-0371 (`zbus_names`, `zvariant` unmaintained) into `cargo deny`.

## [0.1.6] — CI: portfolio job re-pinned to coderipper 0.47.13

The portfolio workflow in `.github/workflows/ci.yml` now points at coderipper 0.47.13, whose reviewed SEC-002 waivers cover the two history findings in `CHANGELOG.md`. No code change. Checked by the Portfolio job on this PR.

— lane: secretant

## [0.1.5] — Changed

README no longer names a release number in its status line or headings, and its known-gaps list says the hidden-prompt (no echo) entry is not tested through a real terminal on Windows or WSL. `.coderipper.toml` declares the volatile names (`minreq`, `crate::cloudflare`) and the composition root (`src/main.rs`), and says `none` for an API budget, owned data and pure components, each with the reason read from the code, so ARC-003, ARC-006, ARC-007, ARC-012 and EFX-001 run instead of reading "not run". One CHANGELOG line for 0.0.3 is reworded so the secret scanner stops matching it in the current tree. Checked by running those five rules with coderipper 0.47.13 (0 findings, all ran) and gitleaks 8.30.1 in dir mode (0 findings). No code change.

## [0.1.4] — Changed

HANDOFF.md rewritten to current state (no code change).

## [0.1.3] — Changed

ROADMAP.md status now matches the forge (rows 1 to 8 merged, 9 to 11 blocked, with the reason). New test `a_truncated_backup_or_bundle_fails_loudly_and_changes_nothing` in tests/cli.rs: a backup or export bundle cut to 0, 1, half and all-but-one bytes fails `restore-test`, `restore` and `import --apply` with exit 1, prints no canary and leaves the store byte-identical (it passed on first run, so it guards the behaviour rather than fixing a bug).

## [0.1.2] — Changed

The command line names where a bundle passphrase comes from with a small enum instead of two `bool` parameters (TYP-007); behaviour is unchanged and the existing `tests/cli.rs` bundle tests cover both paths. `tools/fresh-eyes-trial.sh` carries an SPDX line (SUP-016).

## [0.1.1] — Changed

CI: the Portfolio job moves to CodeRipper 0.47.5 (workflow `c72a6e0`). The rule-id migration found nothing to rename (`.coderipper.toml` already uses numbered ids). No code change.

## [0.1.0] — **BREAKING**: first release with functionality

The first SecretAnt release that does anything. **Breaking** relative to the 0.0.x placeholder line: the public error, state and outcome enums are `#[non_exhaustive]` (a `match` on one needs a wildcard arm).

- `SecretValue` (no `Display`, `Clone` or `Serialize`; `Debug` shows nothing; wiped on drop), `FileStore` (XChaCha20-Poly1305 under a random data key; passphrase (Argon2id), recovery-key and Windows user-account wraps open the same key; atomic writes with one previous generation; owner-only file), `SecretReader` (open, get, list; four error classes and a timeout on every call).
- Backup, restore, restore-test, `doctor`, export and import bundles; delivery plan, apply and verify to files and environment files with a ledger; the `secretant` command line (clap).
- The installer step library (`installer`, `secrets_step`, `place_step`), pre-1.0: may change in 0.2.
- Cloudflare Worker delivery behind the off-by-default `cloudflare` feature: tested against a fake of the documented API only, **not run against the live service**. The default build has 50 packages and no HTTP or TLS crate.
- Not in 0.1.0: audit, macOS and Linux OS-bound wraps, a web interface, remote vaults. See the README.
- Minimum Rust version 1.88, checked in CI. A new developer gets from `cargo add` to the README example in under a minute (fresh-eyes trial, 35 s on 0.0.36).

## [0.0.38] — Changed

README: the ten-line example now shows its `cargo add tempfile` step and what the hidden lines are, and explains the `Features: - cloudflare` line `cargo add` prints. Rustdoc no longer cites ROADMAP rows or `docs/INSTALLER-STEPS.md`. Found by the first fresh-eyes trial; verified by a second.

## [0.0.37] — Added

`tools/fresh-eyes-trial.sh`: sets up the fresh-eyes trial (EXPECTATIONS 6.24). It builds the crate as `cargo package` ships it, makes a fresh project with only the README and rustdoc, prints the brief and times the run; `finish` runs the result. First run (0.0.36, blind Sonnet agent): PASS, one stumble, reported separately.

## [0.0.36] — CI builds on the declared minimum Rust version

New CI job "Builds on the declared minimum Rust version": it reads `rust-version` from `Cargo.toml` (so the promise and the check cannot drift), installs that toolchain and runs `cargo check --locked --all-targets` with default features and with all features; it fails if `Cargo.toml` declares none. No code change. Verified locally on 1.88.0 (both checks pass).

## [0.0.35] — **BREAKING**: 0.1.0 candidate: public enums are non_exhaustive, README and package metadata

Ready for the 0.1.0 publish (list reviewed by the PM). **Breaking:** the public error, state and outcome enums (`StoreError`, `ReadError`, `DeliverError`, `CloudflareError`, `InstallError`, `PlaceError`, `CloudflarePlaceError`, `SecretsError`, `State`, `Action`, `StoreProbe`, `StoreAction`, `StoreApplied`, `SecretAction`, `Level`, `Check`, `Encoding`, `ImportConflict`) are `#[non_exhaustive]`, so a variant added later is not a breaking change; a `match` on one needs a wildcard arm (the command line's own matches have them). Package: the description no longer says "Placeholder"; keywords, categories, `rust-version = "1.88"` (the newest of the dependencies' declared minimums; the crate builds on 1.88.0), docs.rs builds with all features, and `exclude` keeps the lane's own files (`HANDOFF.md`, `ROADMAP.md`, `tools/`, `.github/`, the Humboldt change request, the publish plan, the patent sweep) out of the crate. README: same-user limit first, then a ten-line example that is compiled and run as the crate's doc test, the command-line equivalent, what is in 0.1.0, and that Cloudflare delivery is tested against a fake of the documented API only and has not been run live; the installer modules are stated as pre-1.0 and may change in 0.2. Every `StoreError` and `ReadError` sentence now says what to do next without naming anything (test per class). The dependency count in the README is corrected to 50.

## [0.0.34] — architecture declared for the ARC checks

`.coderipper.toml` declares secretant's architecture (module groups foundation, services, cloudflare, place, cli in four layers) so the ARC checks run instead of reporting "not run"; the code already obeys it (ARC-001 judged 6 edges, ARC-002 found 0 cycles, ARC-005 reported 0). The ARC-009 surface finding (growth since the 0.0.2 skeleton) and the five MOD-008 pass-through Info findings are waived with their reasons: the installer step contract's four calls, and the platform facade. Cargo.lock is updated to the newest compatible versions (cc, const-oid, errno, rustls-webpki; the dependency-freshness findings). No code changes.

## [0.0.33] — command-line basics (clap), tests use what they call

The `secretant` command line is parsed by `clap` (CodeRipper OPS-012) instead of by hand: `--help` and `-h` (also per command) print the help and exit 0, `--version` and `-V` print `secretant VERSION` and exit 0 (OPS-011); a missing command, an unknown flag or command, or a stray argument exits 2 with one fixed sentence that never echoes what was typed (a value given as an argument is still refused and never shown). Unlock options may now come anywhere on the line; if several are given, `--passphrase-stdin`, `--recovery-stdin`, `--os`, `--passphrase-env` win in that order. Commands, arguments, output and exit codes are otherwise as before, checked by the existing `tests/cli.rs` and a new test for help, version and the fixed usage sentence. The tests in `deliver.rs` and `store.rs` that called `apply` and `new_store` and dropped the result now check it (the two unused-return-values findings). Adds the dependency `clap` (no default features; no network or TLS code).

## [0.0.32] — installer worked example and plain-words constant

`secretant::installer::PLAIN_WORDS` and `plain_words(protection)`: the text of DESIGN 8.2 the installer shows before first use. `docs/INSTALLER-EXAMPLE.md` is the worked example; `tests/installer_example.rs` runs it end to end (store, recovery confirmation, secrets, place; a second run changes no file; no secret in anything shown, with a control) and checks the plain words against DESIGN 8.2 word for word and the document against the calls it names.

## [0.0.31] — installer Place step for a Cloudflare Worker

New submodule `secretant::place_step::cloudflare` (feature `cloudflare`), row 8b completed: `probe_cloudflare`, `plan_cloudflare`, `apply_cloudflare`, `read_back_cloudflare`, the same four calls and fingerprint as the file Place step over `cf::plan/apply/verify`. A plan carries the probe it was made from, so `apply_cloudflare` refuses (and sends nothing) if the Worker's secrets or the store changed since; a no-op plan sends no request; all secrets go in one request and the ledger is written only after Cloudflare accepts it. Worker secrets are write-only, so the read-back says unset, stale or current by the ledger, never a value. Plans, reports and errors carry names, indexes, counts and classes only. Verified by `tests/place_cloudflare.rs` against the fake API (value only in the one write body and absent from every plan, report and read-back, with a control; no-op sends nothing; rotation sends only what changed; stale plan; refused token; rejected write leaves the ledger alone). Not published; no live Cloudflare run yet.

## [0.0.30] — installer Place step for files and environment files

New module `secretant::place_step`, row 8b (second half), designed in `docs/INSTALLER-STEPS.md` 4.3: `probe_place`, `plan_place`, `apply_place`, `read_back_place`, a thin step over `deliver` in the same four calls as the Store and Secrets steps. A plan carries the probe it was made from, so `apply_place` refuses (and writes nothing) if a target or the store changed since; a placement that needs nothing is not written (a re-run touches no file); a failing placement leaves its target as it was and the others go on. Plans, reports and read-backs carry names, indexes, versions and classes only. Verified by `tests/place_step.rs` (placed value absent from every plan, report and read-back, with a control; no-op; new version updates only what changed; stale plan; one failure) and two mutations (skip the stale-plan check, write unchanged targets) that each failed a test. Not published.

## [0.0.29] — installer Store step (probe, plan, apply, read_back)

New module `secretant::installer`, row 8a, designed in `docs/INSTALLER-STEPS.md`: `probe_store`, `plan_store`, `apply_store`, `confirm_recovery`, `discard_pending`, `read_back_store`. A new store is written at `PATH.pending` with a passphrase wrap, a recovery wrap and, where asked on Windows, an OS-bound wrap; the recovery key is returned once and the file becomes the store only after `confirm_recovery` opens it with the key the person typed back, so a crash never leaves a store whose key nobody confirmed. An existing store is used and never duplicated; a plan is refused if the situation changed since it was made; an empty passphrase, a damaged file and an OS wrap on a system without one are refused and nothing is written; the library never asks, prints or logs. Verified by `tests/installer.rs` (key and passphrase absent from the pending and final files in plain, bare, upper, lower, hex, base64 and UTF-16 forms with a planted-text control; interruption, stale plan, existing store byte-for-byte) and two mutations (skip the typed-back check, skip the stale-plan check) that each failed a test. Not published.

## [0.0.28] — second passphrase wrap and wrap removal

A store can now have a second holder: `FileStore::add_passphrase_wrap` adds another passphrase with its own salt that opens the same store while the first keeps working (an empty one is refused, and so is one that already opens the store), and `FileStore::remove_wrap(index)` removes one way of opening it (the last cannot be removed). Removal is not revocation, and says so in its doc comment, in `docs/FORMAT.md` and in a test: the data key is unchanged, so an older copy of the file still opens with the removed holder's passphrase; replace the secrets that person could read. New error classes `DuplicateWrap` and `LastWrap`. This is the library part of ROADMAP row 8 (the second holder asked for schools by decision D6); the installer steps follow after the Humboldt answer. Verified by four tests in `src/store.rs` (both holders open; the second passphrase is in the file in no form, with a planted-text control; empty and duplicate leave the file unchanged; removed wraps stop opening, the last is refused), and two mutations (drop the last-wrap check, drop the duplicate check) each failed a test. Removal also rewrites the `.prev` generation without the removed wrap (found in review: `.prev` would otherwise still open with the removed passphrase), tested and mutation-checked. Not published.

## [0.0.27] — row 8 design: installer step library API and Humboldt change request (docs only)

Two design documents and the rulings they rest on, no code. `docs/INSTALLER-STEPS.md` designs the installer step library (`probe`, `plan`, `apply`, `read_back` for the Store, Secrets and Place steps, plan fingerprints, creating a store with the recovery key shown once and confirmed by typing it back, a second holder for schools, an existing store never duplicated, tests written first); `docs/HUMBOLDT-CHANGE-REQUEST.md` asks the Humboldt installer owner to agree, amend or decline eight changes. `ROADMAP.md` and `docs/PUBLISH-0.1.0.md` now record D4 = A and D6 = A (board 319) and D3 = A and D5 = A (board 400) as ruled, so only the Humboldt owner's agreement blocks row 8. Facts about the Humboldt installer are from its design note at its `origin/main`; what it does not say is marked UNVERIFIED. Not published.

## [0.0.26] — installer Secrets step (probe, plan, apply, read_back)

New module `secretant::secrets_step`, row 8b (first half), designed in `docs/INSTALLER-STEPS.md` 4.2: `probe_secrets`, `plan_secrets`, `apply_secrets`, `read_back_secrets`, and `FileStore::put_many` (several new versions, one atomic write, rolled back on failure). A name is given by the caller or generated by the library (N random bytes as standard padded base64 or hex; `TOTP_ENCRYPTION_KEY` is 32 bytes, 44 characters) and a generated value is never returned. A name already in the store is kept unless a rotation is asked, so a re-run writes nothing (file byte-for-byte unchanged); a rotation adds a version and deletes nothing; a plan is refused if the store changed since it was made; empty values, zero lengths, duplicate and bad names are refused before anything is written. Plans, reports and errors carry names, versions and classes only. Verified by `tests/secrets_step.rs` (typed and generated values absent from plan, report, error text and the store file, with a planted-text control; keep-by-default; one write) and two mutations (skip the stale-plan check, make Keep add a version) that each failed a test. The Place step (deliver and Cloudflare wrapped in the same four calls) follows as its own PR. Not published.

## [0.0.22] — HTTP client behind a cargo feature (off by default)

Cloudflare Worker delivery and its HTTP client (`minreq`, with the TLS stack under it) are now behind the cargo feature `cloudflare`, off by default: a consumer of the store pulls no HTTP or TLS crate (the default build is 44 packages in the normal dependency tree, with no HTTP client, TLS or OpenSSL crate in it). Building with the `cloudflare` feature adds `secretant::cf`, the `CloudflareWorker` types and the `cloudflare` command; without the feature that command says so. CI: a new job (`Default build has no HTTP or TLS stack`) fails if the default tree contains any of those crates and checks the feature does bring them in (negative control); the build and test job now also tests and lints with all features. The Cloudflare tests require the feature. Not published.

## [0.0.21] — backup, restore-test, restore, doctor, export, import commands

The command line gains the row 7 commands. `secretant backup DEST` copies the store file as it is (ciphertext, owner-only, never over an existing file) and needs no unlock; `restore-test BACKUP` opens it and decrypts every version, printing counts only; `restore BACKUP [--replace]` checks the backup first, refuses to replace a store unless asked and keeps the old file as `.prev`; `doctor [--header-only]` prints fixed-sentence findings (no name, no path) and exits 1 on a failure; `export BUNDLE` writes every entry and version to a new store file under its own passphrase (asked twice, or `--bundle-passphrase-stdin`); `import BUNDLE` is a dry run listing names and version counts, and `--apply` imports, with `--conflict keep|replace` for names already present (without a choice a conflict refuses and writes nothing; nothing is ever deleted). Verified by `tests/cli.rs`: the backup and the bundle are searched for the recovery key, passphrase and value in plain, bare, upper, lower, hex, base64 and UTF-16 forms (with a planted-text control); a backup that leaks the passphrase and a restore that skips the replace check were each made and each failed a test. An empty passphrase is refused by `init`, every unlock and a new bundle (`StoreError::EmptyPassphrase`, also checked in `FileStore::create`). Not published.

## [0.0.19] — Docs

Docs only; not published.

## [0.0.18] — **BREAKING**: the command line asks for the passphrase without echo

The `secretant` command line no longer reads `SECRETANT_PASSPHRASE` by default. With no unlock option the passphrase is asked on the terminal with echo off (`init` asks twice and refuses a mismatch or an empty one; `put` and `rotate` also ask the value that way when standard input is a terminal). With no terminal there is no silent fallback: the error names the explicit options. `--passphrase-env` (the old variable, only when named) and `--passphrase-stdin`, `--recovery-stdin`, `--os` remain. The prompt goes to standard error and the answer is read from the terminal itself. Adds the `rpassword` dependency. Logic tested with a scripted terminal (`src/prompt.rs`) and the binary tests (no terminal and no option: refused, nothing created, the variable ignored; a mutation that restores the environment fallback fails it). Echo suppression itself is `rpassword`'s and is not asserted in CI. Not published.

## [0.0.16] — Publish plan for 0.1.0 (docs)

Adds `docs/PUBLISH-0.1.0.md`: what 0.1.0 contains and promises, the easy-gate, CI and protection, provenance and licences, name claim, consumer verification (ConfigurAnt adapter, WebHostAnt C7b), the unconfirmed live-Cloudflare limit, the order of ROADMAP rows 7 to 11 with blockers, and six decisions for the PM. Docs only; not published.

## [0.0.17] — SecretReader::list (names only)

Adds `SecretReader::list`: every name in the store, sorted, for adapters that list (WebHostAnt C7b). Names only: the call never reads a value; it is bounded by the same timeout, reads the file afresh, and fails with the same classes as `get`. Additive. Test with a negative control (the value is in the store and `get` returns it, but nothing `list` returns holds it); a mutation that appends values to the names fails it. Not published.

## [0.0.15] — Row 5: delivery plan, apply and verify

Deliver stored secrets to owner-only files and environment files (`src/deliver.rs`, `secretant deliver plan|apply|verify MANIFEST`). `plan` writes nothing; `apply` writes each target atomically and records which version went where in a ledger of names, paths and numbers; `verify` reports in-sync, stale (an older version we placed), drifted (hand edit), missing or loose permissions, and a report never holds a value. A failed target keeps its old content and stays stale. Tests: `src/deliver.rs` (7) and `tests/cli.rs`; two mutations (ledger written before the file, file created without owner-only permissions) each fail tests. Not published.

Place stored secrets as Cloudflare Worker secrets (`src/cloudflare.rs`, `secretant cloudflare plan|apply|verify MANIFEST`), written against Cloudflare's published API (2026-11-12): a preflight list of secret names proves the stored API token before any value is sent, then one bulk request (one new Worker version, all or nothing) carries the values; the ledger is updated only after Cloudflare accepts it. Worker secrets are write-only, so `verify` says set, unset or stale, not that a value matches. The token appears only in the Authorization header and values only in the request body; errors are classes (denied, not found, rate limited, unreachable, timed out, rejected) and never carry response text. Fake-API tests in `tests/cloudflare.rs` (7) and a log-capture test in `tests/cloudflare_logs.rs` (neither the token nor a value appears in any log line at trace level or in any error text, with a negative control); three mutations (ledger recorded before the write, token placed in the URL, token logged) each fail tests. Adds the `minreq` dependency (a blocking client that logs no request or response bytes). Not published.

Library side of ROADMAP row 7 (`src/maintain.rs`, additions in `src/store.rs`, format in `docs/FORMAT.md`). `backup` copies the store as it is (ciphertext, no key, owner-only, never overwrites); `check_backup` opens it and decrypts every version, so a backup with a flipped byte fails loudly; `restore` refuses a backup that does not open and replaces a store only when asked, keeping the old file as `.prev`; `doctor` reads the plain header and the file (and the whole store if given an unlock) and reports findings in fixed sentences with no name, value or path (one way to open the store, no recovery key, passphrase cost below the Argon2id floor, loose permissions, leftover temporary file, damaged previous generation). `FileStore::export_to` writes a bundle that is a store file under its own passphrase; `plan_import` writes nothing; `apply_import` adds new names with all their versions, and for a name already there refuses (default, nothing written), keeps, or adds the bundle's latest as a new version; nothing is ever deleted or overwritten. 6 tests; three mutations (restore without the check, import that does not refuse, doctor that always sees a recovery wrap) each fail one. The command-line commands follow once the prompt change (#14) lands. Not published.

## [0.0.7] — Row 4: the secretant command line

The `secretant` program (`src/main.rs`): `init` (optional recovery key shown once, optional Windows account wrap), `put`, `rotate`, `get` (optionally one version), `list` and `run NAME[,NAME] -- command`. A value is read from standard input and is never an argument, `list` prints names only, errors name a class and nothing else, and `run` gives the child the values in its environment only and removes the unlock passphrase from it. Canary tests in `tests/cli.rs`; two mutations (the passphrase left in the child environment, `list` printing values) each fail a test. Not published.

## [0.0.6]

- Changelog fragments and version stamping adopted: later PRs add one `changelog.d/<topic>.md` fragment and no version edit (`tools/stamp-version.py`, `tools/check-fragment.py`, workflow `.github/workflows/changelog-fragment.yml`). Dry run lists `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`; a real stamp on a scratch copy leaves no old version in any `Cargo.toml` or `Cargo.lock`. Not published.

## [0.0.5]

- Row 3: `SecretReader` for adapters. Open once with a config, then read by name. Failures are one of four classes (not found, denied, unreachable, timed out) and carry no store text. Every call is bounded by a timeout and nothing is cached: each read opens the file afresh. Not published.

## [0.0.4]

- Row 2: two more ways to open the store, a recovery text shown once (never stored readable) and the Windows user account (other systems get a named error). Any one opens the store; losing one still leaves another. The store file is readable by its owner only. Not published.

## [0.0.3]

- `Store` trait and `FileStore` (ROADMAP row 1, second slice): one JSON file; XChaCha20-Poly1305 encryption under a random data key, which is wrapped by an Argon2id passphrase wrap (wrap list ready for more); put/get/get_version/list/describe with versions and non-secret metadata; atomic write keeping one previous generation (`.prev`); errors carry a class and no text. Canary tests (the leak mutation is caught), every flipped ciphertext byte fails, hostile KDF costs refused. Not published.

## [0.0.2]

- `SecretValue` (ROADMAP row 1, first slice): no `Display`, `Clone` or `Serialize`; `Debug` shows nothing; wiped on drop through `redactant`. Canary tests with negative controls. Not published.

## [0.0.1]

- Design note added (`docs/DESIGN.md`): goal, who holds what, interface, stores, push versus pull, ConfigurAnt and web interface integration, installer bootstrap, threat model, build-or-adopt, order and slices, patent queries, decisions. Docs only; not published.

## [0.0.0]

- Name reserved with an empty placeholder crate (published 2026-10-22).
