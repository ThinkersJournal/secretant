# Roadmap

Status 2026-12-25 (main b4666cd, 0.3.12; crates.io max 0.3.9): rows 1 to 11 are done and merged; rows 12 to 14 are follow-ups from reports and trials (12 done in #67, 13 and 14 in #68). Design is `docs/DESIGN.md`. Row numbers here are build order; DESIGN.md section 12 slice numbers are in
brackets. One PR per group of work; known-bad tests first; the gate allocates the version.

**Who is waiting:** nobody on code. ConfigurAnt rows 4 and 25 (the adapter crate) are done against SecretAnt 0.2.1 per ConfigurAnt's own roadmap, read 2026-12-17; re-verifying them against the current version is routed through pm-ants. webservant row 7 (account and certificate keys) was marked blocked on this interface, which exists (`FileStore`, `SecretReader`); its ask about reads during a save is answered by the atomic replace on save (#67). The Humboldt installer: row 8's remainder waits for the installer owner's agreement to `docs/HUMBOLDT-CHANGE-REQUEST.md`.

## v1 = rows 1 to 6 (all merged)

Smallest set that lets ConfigurAnt publish its adapter (rows 1-3) and lets the Humboldt installer keep and place a school's secrets (rows 4-6).

| Row | Deliverable | Test (known-bad first) | Unblocks | Waiting |
|---|---|---|---|---|
| 1 [1] | Library core: `SecretValue` (no Debug/Display/Clone/Serialize, wiped on drop), `Store` trait, the local encrypted file format (random data key, authenticated cipher, the key wrapped by a passphrase wrap; wrap list designed for more), atomic write with one previous generation, `put/get/list/describe` with versions and non-secret metadata, private Redact stub | canary value never in Debug, errors, logs or the file; one flipped byte fails to open loudly; wrong passphrase is a named error; mutation that leaks must fail | everything below; ConfigurAnt can code against the API | nobody can start before it |
| 2 [2] | Key wraps: recovery key (shown once) and Windows OS-bound wrap (DPAPI) so an unattended program opens the store as the same user; explicit owner-only ACL on Windows; several wraps open one data key | losing one wrap still opens via another; no wrap opens it = named error; store file ACL asserted | unattended `get` (ConfigurAnt fetch at program start) | ConfigurAnt adapter |
| 3 [3] | Publish-ready read API for adapters: `open(config)` plus `get(name)` with error classes `NotFound/Denied/Unreachable/TimedOut`; bounded by timeout; no disk cache; README first screen states the same-user limit. Crates.io release 0.1.0 (PM publishes) | adapter-shaped test against ConfigurAnt's `SecretSource` error classes; errors carry no store text | **ConfigurAnt rows 4 and 25** (they write `configurant-secretant`, D8 A) | ConfigurAnt |
| 4 [1] | CLI `secretant`: `init`, `put`, `get`, `list`, `rotate`, `run NAME -- cmd` (value in the child's environment only) | `run` puts the canary in the child env only, never argv; `list` never prints values | person-facing use; installer can shell out | Humboldt installer |
| 5 [4] | Delivery plan/apply/verify for file (owner-only perms) and environment, drift report that never shows values; records what was placed where | pushed file permissions checked; drift detected after a hand edit; failed target stays stale, never half-rotated | ConfigurAnt `env`/`file:` sources work with no new code | Humboldt Docker target |
| 6 [5] | Cloudflare Worker secret delivery (first check the API; Worker secrets are write-only so `verify` says set/unset) | fake-API test: token scope and failure handling; canary absent from requests logged; done: one live run on 2026-12-26 (names listed, dummy values written and re-sent to a throwaway Worker). Not run live: value read-back, deletes, error cases, token scope | the Humboldt Worker's secrets (`TOTP_ENCRYPTION_KEY`, database URL) placed from the school's store | Humboldt installer |

## After v1, in order (rows 7 to 11 done)

| Row | Deliverable | Needs |
|---|---|---|
| 7 [6] | Backup, export/import bundle (dry-run first), restore test, `doctor` | 1, 2 |
| 8 [7] | Installer step library (`probe/plan/apply/read_back`), recovery-key confirmation, Humboldt change request | 2, 7 |
| 9 [2] | macOS Keychain and Linux Secret Service / `systemd-creds` wraps | 2; 2026-11-19: probe job `.github/workflows/os-store-probe.yml` tests whether GitHub-hosted macos-latest (temporary keychain) and ubuntu-latest (gnome-keyring under dbus-run-session) can run the wraps' tests; RESULT 2026-11-19 (PR 40, run 44594742660): both jobs PASSED on GitHub-hosted runners (a keychain write and read back in 3 s; a Secret Service write and read back in 16 s), so row 9 needs no self-hosted runner; slice 1 (2026-11-19, PR 40): `os-keystore` feature, Keychain and Secret Service wraps, tested on those two jobs (`systemd-creds` not started); slice 3 (PR of 2026-11-22): `systemd-creds --user` probe passed on ubuntu-26.04 (systemd 259, PR 42), then wrap kind `os-systemd-creds` built (Linux, `os-keystore`; fallback when the Secret Service wrap fails), tested in the `systemd-creds` job of the probe workflow with `SECRETANT_SYSTEMD_CREDS_REQUIRED=1`; 2026-12-19 (#71): the mutation run on runners where the key store answers (`os-store-mutants.yml`), 0 missed on ubuntu and macOS (`docs/MUTATION-RECORD.md`) |
| 10 [3] | SecretAnt's own ConfigurAnt schema and the cycle check | 3; 2026-11-19: ConfigurAnt 0.7.2 is on crates.io; `configurant.toml` and `tests/own_schema.rs` done (settings that exist today; the rest of DESIGN 6.1 as each is built) |
| 11 [8] | Adopt RedactAnt and AuditAnt when published | those; 2026-11-19: RedactAnt 0.1.2 is published and already used by `SecretValue`; AuditAnt was only a 0.0.0 placeholder then. 2026-12-17: both halves done where they belong: AuditAnt 0.3.1 is adopted in `secretant-mcp` behind the off-by-default feature `audit` (#53, 0.2.13; every tool call is also appended to a hash-chained trail, verified by test and two mutation runs); the store crate stays free of it (no audit in the store, stated in the README) |
| 12 | Atomic replace on save (asked for by webservant) | 11; 2026-12-17: decided (a), atomic replace: a save copies the current file to `.prev`, then moves the new file over the live path in one rename, so a concurrent reader sees the old file or the new one; test `a_reader_never_finds_the_file_absent_or_unreadable_while_another_handle_saves` (reader opens in a loop while another handle saves in a loop). Two simultaneous savers can still race; `Changed` catches a stale handle, as stated at `save` |
| 13 | Run the `hello` tests in CI | 12; 2026-12-18: they already use a fake consent channel (no person, no terminal) and pass here on Windows with `--features hello`; done (#70): the CI step runs `stdio,audit,hello` on ubuntu-latest and windows-latest, so a change to `hello.rs` is tested on every push; the matrix has no macOS runner, which the `hello` tests do not need |
| 14 | A refusal says what to change | 13; 2026-12-18: a short-name path got only `bad-path` (hand-run with a short `TEMP`); every non-success status now carries a fixed `hint` sentence, `crates/secretant-mcp/README.md` lists all 20 words, the tool description names the path rule; tests: `tests/status_words.rs` |
| 15 | Setting `policy.rotate_by_days`: `doctor` warns about each entry not changed for that many days (DESIGN 6.1 `rotate_by` default horizons) | 7, 10; `tests/rotate_by.rs`, red first |
| 16 | Setting `keywrap.methods`: which wraps `init` adds when no flag says (DESIGN 6.1) | 10; built restrict-only: the list can refuse a wrap, never add one. A setting that adds a wrap stays unbuilt, because an ambient variable would then give one more way to open a store that the owner did not type |
| 17 | Setting `delivery.targets`: the directories `deliver` may write in (DESIGN 6.1); built restrict-only: it names no target a manifest could refer to, so an environment variable can never redirect a value | 5, 10 |
| 18 | Setting `retire_after`: how old a replaced version must be to be dropped (DESIGN 6.1) | 10, 15; destroys data, so only `retire NAME --apply` drops; the setting alone never does, on a write or a read |
| 19 | Setting `egress.allow` with the test DESIGN section 2 asks for (no outbound call except to a named target) | 6, 10; built restrict-only for `secretant cloudflare`: unset changes nothing, so it is not DESIGN section 2's deny-by-default, and the manifest still names the target |
| 20 | `deliver plan` must not say `create` or `update` where `apply` cannot succeed for an environment file: a value with a line break or bytes that are not text (or a bad variable name). Plan says so instead | 5; red first. Today, for a two-line value: `plan` prints `NAME create: TARGET (VAR)` and exits 0; `apply` prints `NAME failed: the value does not fit that kind of target: TARGET (VAR)` and exits 1. The current limit is stated in the README; `a_multi_line_value_plans_create_for_an_env_file_and_fails_to_apply` pins it and changes with this row |
| 21 | `docs/CLAIMS-RUSTDOC.md`, the census of the rustdoc and `--help` claims, added once the settings and tests it cites are on main (12-29, with rows 15 to 19) | rows 15, 16, 19 |

## NOT in v1

- Web interface (needs HTTPAnt, APIAnt, WebHostAnt, none built); D7 A puts it last.
- Pull mode / local agent, consumer policy.
- Remote vault clients (OpenBao, Infisical, 1Password, cloud managers).
- Hardware-bound wraps (Hello/FIDO2/TPM), Shamir-split recovery keys.
- Roles beyond the owner; SentinelAnt/NotificAnt alerts; hash-chained audit beyond a private stub.
- macOS and Linux OS-bound wraps (row 9): v1 targets Windows first because the installer does; passphrase and recovery wraps work everywhere.
- `with-secret` convergence (D8); provider-side rotation; Cloudflare targets beyond Worker secrets.

## Open decisions (the PM sends them to CireSnave)

Full text and options: `docs/DESIGN.md` section 14. Rulings (the PM, 2026-11-14): board 319 (2026-10-28), CireSnave verbatim "1: recommended.", ruled all of D1 to D8 as recommended, so **D4 = A and D6 = A** (row 8's installer requirements: school secrets stay with the school; recovery key shown once, a required confirmation it was written down, a prompt for a second holder). D3 = A and D5 = A: board 400. No decision blocks rows 1 to 8 now; row 8's remaining blocker is the Humboldt installer owner's agreement to `docs/HUMBOLDT-CHANGE-REQUEST.md`. D2 and D7 gate the web interface only; D8 gates row 10 and `with-secret` work.
