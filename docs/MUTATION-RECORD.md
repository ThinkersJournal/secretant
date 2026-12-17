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

## Not yet run

`src/store.rs`, `src/cloudflare.rs`, `secretant-mcp` and the command line (`src/main.rs`). Each is a separate run of the command above; add its table here when it finishes.
