# Mutation record

What `cargo mutants` found when run on this crate, which tests were added because of it, and which survivors remain with the reason. Commands run through the shared build slots as
`cargo mutants -p secretant -f <file> --no-shuffle --jobs 2 --timeout 300 -- --locked --lib`, from a tree with no uncommitted tracked changes except the tests named here. A survivor is not a bug by itself; it is a behaviour no test pins.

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

## Not yet run

`src/store.rs` on Linux with `--features os-keystore`, `secretant-mcp` and the command line (`src/main.rs`). Each is a separate run of the command above; add its table here when it finishes.
