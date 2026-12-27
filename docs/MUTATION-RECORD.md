# Mutation record

What `cargo mutants` found when run on this crate, which tests were added because of it, and which survivors remain with the reason. Commands run through the shared build slots as
`cargo mutants -p secretant -f <file> --no-shuffle --jobs 1 --timeout 600 -- --locked --lib` (test arguments per file below), from a tree with no uncommitted tracked changes except the tests named here. A survivor is not a bug by itself; it is a behaviour no test pins.

## `src/deliver.rs` (2026-12-17, main e52e928 plus the tests below)

| Round | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| 1, before this record's tests | 106 | 64 | 22 | 20 |
| 2, with them | 106 | 84 | 2 | 20 |

Round 1 survivors and the test that now catches each:

- `Display for DeliverError` (fixed sentences): `each_error_class_has_its_own_fixed_sentence`.
- `parent_missing`, the "no directory part" guard: `a_bare_file_name_has_no_parent_directory_to_miss`.
- `Ledger::open` and `current`, a non-"not found" read error taken for absence: `a_directory_in_place_of_a_file_is_an_error_never_taken_for_absence`.
- `Ledger::entries`, `version`, `version_by`, `record_by`: `the_ledger_reports_and_updates_what_was_placed`.
- `valid_var`: `a_variable_name_must_be_a_plain_identifier`.

**Survivors left (2), both unreachable by a test that can tell them apart:**

1. `state_of`: `v < info.latest` to `v <= info.latest`. When the ledger's recorded version equals the latest, the stored "old" value is the latest value, and the earlier check has already returned for a target that holds it; so `Drifted` comes out either way. Equivalent.
2. `render`: the `NotFound` guard replaced by `true` for reading an existing env file. Every read that fails for another reason (a directory in the way, no permission) also fails the write that follows, with the same `DeliverError::Io`; the one difference would be a file that can be written but not read, which the test machine cannot make portably. Equivalent in practice.

## `src/maintain.rs` (2026-12-17)

| Round | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| 1 | 22 | 11 | 7 | 4 |
| 2, with the tests below | 22 | 18 | 0 | 4 |

Round 1 survivors: the key-derivation floor `19 * 1024` (two operator changes) and the four comparison and guard changes of the floor test, and the "no way to open the store" arm. Caught by `the_key_derivation_floor_is_exactly_19_mib_and_two_passes` (exact floor, one step below each number, and each number alone) and `a_store_with_no_way_to_open_it_is_a_failure` (a store file whose wrap list is emptied by hand). No survivors left.

## `src/store.rs` (2026-12-17, Windows, default features)

Run as `cargo mutants -p secretant -f src/store.rs ... -- --locked --lib`; round 2 also ran `--test two_writers`, because the compare-before-save check is pinned there, not in the unit tests.

| Round | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| 1 (`--lib` only) | 293 | 146 | 100 | 47 |
| 2 (`--lib --test two_writers`, with the tests below) | 293 | 173 | 73 | 47 |
| 3 (`check_unchanged` only, with the file-gone test) | 5 | 5 | 0 | 0 |

So 176 caught and 70 missed, 47 unviable. New tests: `key_derivation_costs_are_accepted_only_inside_their_bounds`, `debug_output_is_a_fixed_redacted_word`, `a_directory_is_an_io_error_and_only_a_missing_file_is_no_such_store`, `inspect_refuses_a_file_whose_nonce_or_ciphertext_is_not_hex`, `put_many_returns_each_new_version_and_stamps_a_real_time`, `a_passphrase_wrap_added_with_default_costs_opens_the_store`, and in `tests/two_writers.rs` `a_file_that_is_gone_or_unreadable_or_damaged_refuses_the_save_in_its_own_words`.

**The 70 survivors, by reason:**

- **66 are in code this build never compiled** (`cargo mutants` lists every function in the file, whatever its `cfg`): the macOS and Linux keystore wrap (`os::keystore`, feature `os-keystore`), the `systemd-creds` wrap, the non-Windows stand-ins for `os::protect` and `os::unprotect`, `os::is_private` for Unix, and the `try_wrap` arm for `systemd-creds`. A mutant there cannot fail a test that does not contain it, so these are *not* shown to be caught or missed by tests. They are exercised on the ubuntu CI job (`store_file_is_owner_only_on_unix` and the keystore and `systemd-creds` round trips); a mutation run on Linux with `--features os-keystore` is the way to measure them and has not been done.
- **3 are the domain prefix in `os::restrict` (Windows ACL)**: the guard `!d.is_empty()` decides whether the account is written `DOMAIN\user` or `user`. `icacls` resolves both spellings to the same account, so the resulting ACL is the same and the ACL test cannot tell them apart. Equivalent.
- **1 is `from_hex`, `|` replaced by `^`** in `nib(a) << 4 | nib(b)`: the two operands never share a set bit, so both operators give the same byte. Equivalent.

## `src/cloudflare.rs` (2026-12-17, Windows, `--features cloudflare`)

Its tests are integration tests against a fake API on localhost (`tests/cloudflare.rs`, `cloudflare_logs.rs`, `place_cloudflare.rs`), so the run must name them: with `--lib` alone every mutant survived (0 of 55 caught), which says the unit tests do not reach this file, not that it is untested.

| Round | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| 1 (`--lib` only) | 55 | 0 | 41 | 14 |
| 2 (with the three integration test files) | 55 | 35 | 6 | 14 |
| 3 (with the tests below) | 55 | 41 | 0 | 14 |

Round 2 survivors and the test that now catches each: the fixed sentences of `Display for CloudflareError` (`each_error_class_has_its_own_fixed_sentence`); the ledger key `cf:<account>/<script>#<VAR>` (`the_ledger_records_the_account_script_and_variable_of_each_secret`); the `MAX_BULK` boundary (`exactly_the_most_secrets_one_request_may_carry_is_sent_and_one_more_is_not`); and the two `||` in the bearer-token check, an empty token or one holding a space, a tab, a control character or a line break (`a_token_that_cannot_be_a_header_is_refused_before_any_request`, which also asserts no request left). No survivors left.

## Rerun at `--jobs 1` (2026-12-18, main 1eeaf17)

The first runs above used `--jobs 2`, and the Linux run also a single shared `CARGO_TARGET_DIR`. A control showed that is unsafe: on Linux `os::is_private -> true` (non-Windows) was reported missed, yet the same change made by hand fails `delivered_files_are_owner_only_and_loosening_is_reported`, and a `--jobs 1` run of that function reports it caught. So every recorded run was repeated at `--jobs 1` (one build at a time in the build slot's target directory), each from a tree with no uncommitted tracked changes.

| File (tests) | Old (`--jobs 2`) caught / missed / unviable | `--jobs 1` | Same missed list? |
|---|---|---|---|
| `deliver.rs` (`--lib`) | 84 / 2 / 20 | 84 / 2 / 20 | yes, same two |
| `maintain.rs` (`--lib`) | 18 / 0 / 4 | 18 / 0 / 4 | yes |
| `store.rs`, Windows (`--lib --test two_writers`) | 176 / 70 / 47 | 176 / 70 / 47 | yes, identical names |
| `cloudflare.rs` (cloudflare tests, `--features cloudflare`) | 41 / 0 / 14 | 41 / 0 / 14 | yes |
| `store.rs`, Linux, `--features os-keystore` | 171 / 56 / 66 | 174 / 52 / 67 | no, see below |

No Windows run changed. The Linux run changed in both directions:

- **Old caught, now missed (1):** `os::protect -> Option<Vec<u8>> with None` at `store.rs:1006`. That function is `#[cfg(windows)]`: it is not compiled on Linux, so no test there can catch it. The old "caught" was a wrong result of the shared target directory. Missed on Linux because not measured there; the Windows run measures it (the 70 above).
- **Old missed, now caught (5):** `os::keystore::protect -> Some(vec![1])` (:1137), `os::systemd_creds::protect -> Some(vec![])` (:1189), `os::is_private -> true` (:1282), `from_hex` `|` to `&` (:239), `FileStore::add_os_wrap -> Ok(())` (:617).

### `src/store.rs` on Linux (WSL Ubuntu 24.04, `--features os-keystore`, `--jobs 1`, tests `--lib --test two_writers --features os-keystore`)

293 mutants: 174 caught, 52 missed, 67 unviable. Survivors by code path:

- `from_hex` `|` to `^` (`:239`): equivalent, as recorded for Windows (the nibble operands share no set bits).
- `try_wrap` arms for `("os-dpapi" | "os-keystore", Unlock::Os)` and `("os-systemd-creds", Unlock::Os)` (`:421`, `:427`) and `push_os_wrap -> Ok(())` (`:629`): the tests that reach them skip when no OS key store answers (see below).
- `os::protect` / `unprotect` at `:1006` to `:1071`: the Windows (DPAPI) bodies, `#[cfg(windows)]`, not compiled on Linux; the Windows run measures them.
- `os::protect` / `unprotect` at `:1094`, `:1102`: the stubs for a build with neither Windows nor `os-keystore`, not compiled in this run (the default-feature Linux build would measure them).
- `os::keystore::{ready, protect, unprotect}` (`:1117` to `:1148`) and `os::systemd_creds::{run, protect, unprotect}` (`:1175` to `:1193`): their tests (`os_wrap_round_trips_and_a_wrong_item_does_not_open`, `systemd_creds_wrap_round_trips_and_a_damaged_blob_does_not_open`) print a skip and pass when this distribution has no Secret Service or `systemd-creds` answering; the CI jobs set `SECRETANT_OS_WRAP_REQUIRED=1` so there they must work. These mutants are not measured here, and the baseline passing says nothing about them.
- `os::is_private` (`:1200`) and `os::restrict` (`:1237` to `:1267`): the Windows ACL bodies, not compiled on Linux.

### The OS key wrap code on runners where the key store answers (2026-12-19, `.github/workflows/os-store-mutants.yml`)

`cargo mutants --features os-keystore --file src/store.rs --re 'os::keystore|os::systemd_creds|try_wrap|push_os_wrap|add_os_wrap' --no-shuffle --jobs 1 --timeout 600 -- --locked --lib --test installer`, in a GitHub-hosted runner with the key store required (`SECRETANT_OS_WRAP_REQUIRED=1`, `SECRETANT_SYSTEMD_CREDS_REQUIRED=1`), so the wrap tests fail instead of skipping. cargo-mutants 27.1.0.

| Runner | Tree | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|---|
| ubuntu-latest (gnome-keyring under `dbus-run-session`; `systemd-creds --user`) | 8bfa6a7 (tests as on main) | 61 | 23 | 5 | 33 |
| ubuntu-latest | f2e4e92 (with the two new tests) | 61 | 28 | 0 | 33 |
| macos-latest (a temporary default Keychain), `--exclude-re systemd` (Linux-only code) | f2e4e92 | 32 | 19 | 0 | 13 |

The five survivors on ubuntu, and what caught each: `os::keystore::ready` to `true` and to `false`, `os::keystore::protect` to `None` and `delete !` in it (`:1120`, `:1140`): `add_os_wrap` falls back to `systemd-creds` when the Secret Service fails, and the old round-trip test accepted either wrap kind, so a broken Secret Service wrap went unnoticed. `os_wrap_keystore_itself_holds_the_key_and_gives_it_back_only_for_its_own_item` calls the keystore wrap directly (round trip, another item name, a name that is not text, an empty name, two protections are two items). `os::systemd_creds::run` `&&` to `||` (`:1188`): `systemd_creds_returns_a_key_only_for_a_good_credential_with_something_in_it` (a credential of an empty value must give no key, and a damaged one none).

With this run the "not measured" keystore and `systemd-creds` mutants of the Linux table above are measured: all caught or unviable on both runners. The two Windows-only and the Unix stub mutants named above stay with the runs that compile them. The workflow is manual (and runs when its own file changes); it is not a required check.

## `secretant-mcp` (2026-12-18, `--all-features`, `--jobs 1`)

`cargo mutants -p secretant-mcp --all-features --no-shuffle --jobs 1 --timeout 600 -- --locked`, run through the build slot (its shared target directory; one build at a time), from a tree with no uncommitted tracked changes.

| Round | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| 1, tests as on main (c404de1) | 176 | 136 | 22 | 18 |
| 2, with the tests of this change (d9d19ab; 21 more mutants: the new `hint` table) | 197 | 173 | 6 | 18 |
| 3, `Face::deliver` and `Face::resolve` only, with two more tests | 22 | 19 | 2 | 1 |
| 4, the binary without `hello` (`--features stdio --test binary`, only `src/bin/secretant-mcp.rs`) | 4 | 2 | 1 | 1 |

(An earlier `--jobs 2`, features `audit` only run, 126 / 41 / 9, is not used: it compiled neither the hello nor the stdio code. Round 1's first attempt failed its baseline because `tests/wire.rs` failed on `main`, which CI did not run; fixed in #67.)

Round 1 survivors and what now catches each:

- `state_word` arms `Stale`, `Drifted`: `verify_says_in_sync_stale_drifted_and_missing`.
- `deliver_word` arm `Store(_)`: `a_store_that_cannot_be_read_is_a_store_error_not_a_missing_name`.
- `plain` UNC guard: the unit test `the_verbatim_prefix_is_stripped_but_a_unc_path_is_left_alone`.
- `AuditTrail::verify -> Ok(())`: `a_record_changed_in_place_makes_the_chain_fail_to_verify`.
- `rfc3339_utc` (three operators): `every_day_from_1970_to_2400_is_right`, a day-by-day walk of the calendar.
- `HelloApprover::identity_error`: `the_reason_no_requester_was_placed_is_reported_and_only_then`.
- `serve.rs` `schema`, `placements_schema`, `get_info`: the unit tests `four_tools_each_with_an_object_schema_and_the_placements_shape` and `the_server_says_what_it_is_and_that_no_tool_returns_a_value`.
- `subject::format` `>` to `==` and `>=`: `a_name_may_be_exactly_the_cap_and_one_more_is_too_long`.
- `Face::deliver` cleanup of a placement that does not check out (two mutants): `a_placement_that_does_not_check_out_afterwards_removes_a_file_it_created` and `..._never_removes_a_file_that_was_already_there` (a store whose second read disagrees with its first).
- `Face::resolve` NotFound guard to `true`: `a_name_the_system_cannot_look_up_is_an_io_word_not_a_missing_file` (Windows only: `*` is not a legal file name character, so the lookup itself fails).

**Survivors left (2), both equivalent:**

1. `Face::deliver`, `again == p` guard to `true` (`lib.rs:411`). `resolve` returns `Ok` only when the canonical path equals the typed path (the exact-spelling rule), so for the same request the second `prepare` that succeeds always returns the same placement; the arm where it succeeds with a different one cannot be reached. A directory swapped after approval makes `prepare` fail, which the `_` arm handles and `a_directory_swapped_for_a_link_after_approval_does_not_redirect_the_write` pins.
2. `Face::resolve`, `||` to `&&` in the first check (`lib.rs:484`). Same outcome either way: a relative path, or an absolute path with `..`, is refused by the exact-spelling comparison further down with the same word, `bad-path`. The first check is the cheaper, earlier refusal.

Round 4: the binary's `approver` for a build without `hello` (`bin/secretant-mcp.rs:44`) is caught by `a_build_without_hello_denies_every_delivery`. The one survivor in that run, the `hello` arm at `:40`, is code that build does not compile (cargo-mutants lists it regardless); it was caught in round 2, which compiles `hello`.

## The command line, `src/main.rs` (2026-12-18, Windows, `--features cloudflare`, `--jobs 1`)

`cargo mutants -p secretant --features cloudflare --no-shuffle --jobs 1 --timeout 600 --file src/main.rs -- --locked --bin secretant --test cli --test place_cloudflare`, run through the build slot (its shared target directory), from a tree with no uncommitted tracked changes.

| Run | Tree | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|---|
| 1, whole file | main 2f9ea8f | 88 | 45 | 31 | 12 |
| 2, only the functions the fix changed or added (`--re`) | the fix, first form | 47 | 45 | 2 | 0 |
| 3, `out_of_sync` and `go` | after run 2's two survivors | 9 | 8 | 1 | 0 |
| 4, `still_bad` and `go` | the tree of this change | 8 | 8 | 0 | 0 |
| 5, `go` after the empty-value guard on `put` and `rotate` was added | head ec15ab0 plus the fragment | 6 | 6 | 0 | 0 |

Run 5 caught: `go` `How::Passphrase`, `How::Env`, `How::Prompt` arms (`main.rs:483-485`), `==` to `!=` at `:581` and `:718`, and `delete !` at `:649`. cargo-mutants makes no mutant of the empty-value guard itself (`if value.is_empty() { return Err(..) }` has no operator or match arm to change), so it was measured by hand: with the condition made `false && value.is_empty()`, `an_empty_value_is_refused_by_put_and_rotate_and_changes_nothing` fails (`tests/cli.rs:94`); with the guard restored it passes.

Runs 2 to 4 re-measure only the functions that changed; the rest of the file is unchanged since run 1 and was not rerun.

Run 1 survivors (31), by cause:

- `default_store` (2): no test set the environment. Now `default_store_from` takes its environment as an argument and `the_default_store_follows_the_environment_in_order` checks the order (explicit variable, then the per-user one) on each platform.
- `Level::Info` arm of the doctor tag (1): `level_tag` and `each_doctor_level_has_its_own_tag`.
- the name check of `run` (2, `&&` to `||`): `valid_env_name` and `run_accepts_only_environment_variable_names` (empty, leading digit, `-`, space, `=`, `.`).
- the Cloudflare error arms (10, one per `CloudflareError` variant), the Cloudflare plan words (3) and verify words (3), and the deliver verify words `Stale`, `Missing`, `LoosePerms`, `Unreadable` (4) and the deliver plan words `Update`, `Unchanged` (2): the `cloudflare` command cannot reach a fake API from a test (its base URL is not settable from the command line, on purpose), and no test drove those states. The sentences now come from `cf_fail`, `cf_plan_word`, `cf_verify_word`, `plan_word`, `verify_word`, each with a unit test that names every variant's exact sentence.
- `deliver_fail` arms `Store`, `Io`, `Unsupported` (3): unit test `each_delivery_error_has_its_own_sentence`.
- the Cloudflare verify exit status (`|=` to `&=`, `!=` to `==`; 2): `still_bad` and `only_in_sync_is_not_a_failure`. Runs 2 and 3 found that the first two forms of that fix left one survivor each; run 4 has none.

**Survivors left: none** in the functions measured by run 4. The command's own `cloudflare` flow (reading the manifest, calling the API, printing) still has no end-to-end test from the command line; only the library is tested against a fake API (`tests/place_cloudflare.rs`).

## `read`, `value`, `prompt`, `secrets_step`, `place_step`, `installer` (2026-12-19, `--jobs 1`)

One run per file, from main 1c00d20, each as `cargo mutants -p secretant --no-shuffle --jobs 1 --timeout 600 --file src/<file>.rs -- --locked --lib --test secrets_step --test place_step --test installer --test installer_example --test wipe_on_drop --test own_schema`, through the build slot, its own output directory (`mut-rest-<file>`). The `cloudflare` module of `place_step.rs` is compiled only with the feature, so it got its own run (`--features cloudflare --re 'cloudflare::' -- --lib --test place_cloudflare`).

| File | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| `read.rs` | 11 | 4 | 2 | 5 |
| `value.rs` | 9 | 8 | 0 | 1 |
| `prompt.rs` | 10 | 0 | 5 | 5 |
| `secrets_step.rs` | 56 | 44 | 5 | 7 |
| `place_step.rs`, no feature | 40 | 11 | 22 (19 are the `cloudflare` module, not compiled) | 7 |
| `place_step.rs`, `cloudflare::` with the feature | 19 | 9 | 2 | 8 |
| `installer.rs` | 23 | 12 | 5 | 6 |

Survivors, by cause, and what covers them now:

- Debug and Display text (`ReadConfig`, `SecretReader`, `SecretsError`, `SecretsPlan`, `PlaceError`, `CloudflarePlaceError`, `InstallError`; 9): each now has a test of its exact text.
- `From<StoreError>` arms (`SecretsError::BadName`, `InstallError::Exists`, `EmptyPassphrase`, `Io`; 4): a test maps every store error and checks the result.
- `is_noop` and `read_back_place` returning a fixed value (3): the first plan is asserted not a no-op and the read-back asserted to have one state per placement.
- `discard_pending` ignoring every error kind (1): a test makes the pending name a directory and expects `Io`.
- `Terminal::secret` terminal test (3: `||` to `&&`, two `delete !`) and `new_passphrase` / `new_bundle_passphrase` `!=` to `==` (2): the first run measured `prompt.rs` with `--lib`, which does not contain the binary's `prompt` module, so all five showed as missed; they are measured with `--bin secretant`. The terminal test is now the function `has_terminal`, tested for all four cases.
- `base64_standard` `|` to `^` at `secrets_step.rs:277` and `:278` (2): equivalent. The three shifted parts occupy disjoint bits, so `|` and `^` give the same result for every input; no test can tell them apart.

A second run of the survivors' functions (`--re`, `--features cloudflare`, over the five files, `--lib` and the integration tests) found 34 mutants: 24 caught, 7 unviable, 3 missed, all in `Terminal::secret` (the binary's module, outside `--lib`). A third run, `--file src/prompt.rs --re 'has_terminal|Terminal' -- --bin secretant`: 5 mutants, 2 caught, 1 unviable, 2 timeouts (`delete !` in `Terminal::secret` and `has_terminal` returning `true` make the real prompt wait for typed input, which the 600 s limit ends; counted as detected, not as caught by an assertion). Missed after all runs: 0 apart from the two equivalent `base64_standard` mutants.

## Functions changed since 1c00d20, and the delete functions (2026-12-21, from main 4d50c24 code)

`cargo mutants -p secretant --no-shuffle --jobs 1 --timeout 600`, through the build slot, a clean tracked tree.

| Run | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|
| `src/store.rs`, `--re 'FileStore::(delete\|next_version\|deleted\|drop_previous\|apply_import\|save\|put\|put_many)\|Store::delete'`, tests `--lib --test delete --test flipped_bytes` | 39 | 35 | 2 | 2 |
| `src/main.rs`, `--re 'api_base\|loopback_http_url\|has_terminal'`, `--features test-base-url`, `--bin secretant` | 13 | 10 | 1 | 2 |

Missed, by function:

- `FileStore::drop_previous`, match guard `e.kind() == NotFound` replaced with `true`: a `.prev` that could not be removed was reported as success. Now covered by `dropping_the_previous_generation_reports_a_file_that_cannot_be_removed` (`tests/delete.rs`; passes). Rerun on `FileStore::drop_previous` alone (`--re 'FileStore::drop_previous'`, `--test delete`): 4 mutants, 4 caught, 0 missed (the `NotFound` guard replaced with `true` is now caught).
- `FileStore::save`, the same guard on the read of the live file: equivalent. With the guard true the read error is ignored, and the rename that follows fails with the same `Io`.
- `loopback_http_url`, `||` replaced with `&&` at `src/main.rs:388` (the `authority.is_empty() || authority.contains(['@', '\\', ' '])` refusal): equivalent for every input. An empty authority is refused by the host check and one with `@`, a backslash or a space by the host, port or bracket checks that follow, so the early refusal is a second layer that no input can tell apart from the later ones.

## Code new in #81 (2026-12-24, `81da645`)

**Invalid run, no counts:** `cargo mutants --workspace --in-diff` on the Rust diff from `9f0863a` listed 25 mutants and tested none: the unmutated baseline did not finish in 600 s.

**Run with counts:** `cargo mutants -p <package> --in-diff` on the same Rust diff, one package at a time, `--no-shuffle --jobs 1`, both profiles at `opt-level = 2`, after a timed unmutated baseline.

| Package | Tests | Baseline | Limit per mutant | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|---|---|---|
| `secretant` | `--lib --bins --test cli --test readme_claims` | 137 s | 685 s | 18 | 13 | 2 | 3 |
| `secretant-mcp` | `--lib --test status_words` | 3 s | 300 s | 7 | 7 | 0 | 0 |

Both misses are in `state_of`, on the guard `v < info.latest && held == old` (`src/deliver.rs:349`); both survived the run.

- `<` replaced with `<=`: judged equivalent by reading, not proven. With `v == latest` and equal bytes, the function has already returned `in-sync` or `loose-permissions`.
- `&&` replaced with `||`: a gap in the tests of that run. A hand edit of a file placed from an older version would read `stale`, not `drifted`. The test `deliver_exits_0_when_all_is_well_and_1_when_a_placement_is_not` was added after the run; with the change hand-applied it fails by name (`verify` says `stale`, expected `drifted`; 2026-12-25).

**Code new after #81** (the diff from `0059f128`): its Rust changes are all in tests, and `cargo mutants --workspace --list --in-diff` on it listed no mutants (the same command lists 25 on #81's diff), 2026-12-25.

## Deliver plan and an entry that cannot be read (2026-12-26, `f173de0`)

`cargo mutants -p secretant --in-diff` on the Rust diff from `9ef7d29`, `--no-shuffle --jobs 1`, both profiles at `opt-level = 2`, tests `--lib --bins --test cli --test readme_claims`, unmutated baseline 103 s, limit 515 s per mutant: 8 mutants, 6 caught, 0 missed, 2 unviable.

## Bundle passphrase message and the `denied` hint (2026-12-26, `fed49ef`)

`cargo mutants --in-diff` on the Rust diff from `e4e4a9a`, `--no-shuffle --jobs 1`, both profiles at `opt-level = 2`. Overall: 9 mutants = 7 caught + 2 unviable + 0 missed. An unviable mutant did not compile and is not a detection.

| Package | Build | Baseline | Mutants | Caught | Missed | Unviable |
|---|---|---|---|---|---|---|
| `secretant` (`--lib --bins --test cli --test readme_claims`) | default | 75 s | 2 | 0 | 0 | 2 |
| `secretant-mcp` (`--lib --test status_words`) | without `hello` | 5 s | 7 | 6 | 1 | 0 |
| `secretant-mcp` (`--lib --test status_words`) | `--features hello` | 3 s | 7 | 5 | 2 | 0 |

The 7 `secretant-mcp` mutants are the same in both builds; each is caught in at least one. Per-build misses, all in `hint`, each equivalent in the build that missed it, reasoned, not proven:

- without `hello`, `crates/secretant-mcp/src/lib.rs:584` guard `cfg!(feature = "hello")` replaced with `false`: the guard is already false in that build.
- with `hello`, `crates/secretant-mcp/src/lib.rs:584` the same guard replaced with `true`: the guard is already true in that build.
- with `hello`, `crates/secretant-mcp/src/lib.rs:585` match arm `"denied"` deleted: the guarded arm above always takes `denied` first in that build.

## `check_backup` after #79 (2026-12-26, `6d81028`)

`cargo mutants -p secretant -f src/maintain.rs --re check_backup --no-shuffle --jobs 1`, both profiles at `opt-level = 2`, tests `--lib --test delete --test flipped_bytes --test readme_claims --test cli`, unmutated baseline 82 s: 5 mutants = 4 caught + 1 unviable + 0 missed.

## ROADMAP rows 15 to 19 (2026-12-26 and 2026-12-27)

`cargo mutants -p secretant --features test-base-url --in-diff`, `--no-shuffle --jobs 1`, both profiles at `opt-level = 2`, each on the Rust diff of its rows.

- Rows 15, 16 and 19: 19 mutants = 13 caught, 4 missed, 2 unviable. The misses were in `now_unix` and `host_of`; each got a unit test, and a rerun of those 4 caught all 4.
- Rows 17 and 18 (`ce24ce2..ce1fbf2` of `src/main.rs` and `src/store.rs`; tests `--lib --bins --test retire --test delivery_targets --test rotate_by --test cli --test delete --test own_schema --test readme_claims`; baseline 155 s, limit 775 s): 27 mutants = 26 caught, 1 missed. The miss, the guard on an empty parent directory in `allowed_by_delivery_targets`, was a gap: a target given as a bare file name had no test. `a_bare_file_name_is_judged_by_the_directory_the_command_runs_in` was added after the run and fails with that change hand-applied.
