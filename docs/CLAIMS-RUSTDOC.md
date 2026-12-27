# Rustdoc and `--help` claims and the tests that hold them

Made 2026-12-27 on `lane/secretant-d61` (base `f5bb2bb`). `L` is the line in the file on this branch. Scope: `///` and `//!` of public items in `src/*.rs`, the `//!` of `main.rs` and `prompt.rs`, and the `--help` texts. Comments on private items are not censused. `README.md`, `crates/secretant-mcp/README.md` and the service guide are in `docs/CLAIMS.md`.

Status: **break-checked** = a test in the row was seen to fail on a hand break (listed at the end; not every test or clause was broken); **read** = mapped by reading the test, not broken; **UNTESTED** = a test could hold it and none does; **hand** = needs a terminal, a second user or a live service; **states-a-limit**; **design-statement** = not behaviour, or held by the compiler.

## `src/lib.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 7, 10 | the installer has Store and Place step modules (probe, plan, apply, read back) | `the_worked_example_installs_from_nothing_and_a_second_run_changes_nothing` | read |
| 13 | the Secrets step stores given or generated secrets | `a_generated_key_is_32_random_bytes_in_padded_base64_and_never_returned`, `a_typed_value_appears_in_no_plan_report_error_or_the_store_file` | read |
| 20 | `cf` needs the `cloudflare` feature | CI job "Default build has no HTTP or TLS stack" | read |

## `src/value.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 2 | a secret's content travels only in `SecretValue` |  | design-statement |
| 4 | no `Display`, `Clone`, `Serialize` | `has_no_display_clone_or_serialize` | break-checked |
| 4 | `Debug` shows nothing | `debug_shows_nothing`, `debug_is_not_empty_so_a_reader_sees_it_is_a_secret` | break-checked |
| 5 | the bytes are wiped on drop | `a_secret_value_is_zero_when_freed_and_a_plain_vec_is_not` | break-checked |
| 6 | the wipe is best effort; memory is not locked; copies made after `expose` are the caller's |  | states-a-limit |
| 12 | the bytes come out only through `expose` | private field (compiler) | design-statement |
| 16 | `new` and `from_string` move the value in, leaving no copy with the caller | Rust ownership (signature) | design-statement |
| 26 | `expose` gives the content | `expose_returns_the_exact_bytes` | read |
| 31, 36 | `len` and `is_empty` report the length | `expose_returns_the_exact_bytes`, `empty_value_is_allowed_and_reported` | read |

## `src/read.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 4 | `open` then `get`; four error classes | `get_returns_the_value_and_not_found_is_its_own_class`, `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable`, `a_slow_open_times_out_within_the_bound` | read |
| 7 | an error carries its class only: no store text, name or path (also `ReadError` "Class only") | `errors_and_handles_carry_no_store_text` | break-checked |
| 9 | no cache: a rotated value is seen on the next call; `get` reads afresh | `no_cache_a_rotated_value_is_seen_on_the_next_get` | read |
| 12 | every call is bounded by `config.timeout` | `a_slow_open_times_out_within_the_bound`, `a_get_and_a_list_are_bounded_by_the_timeout_too` | break-checked |
| 14 | any process of the same user can do what this API does; no defence against it |  | states-a-limit |
| 26 | `ReadUnlock`: passphrase, recovery key text, or the OS wrap | `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable`, `a_service_reads_with_the_os_wrap_and_no_passphrase` | read |
| 32 | the OS wrap works for the same user on the same machine only | needs a second user or machine | hand |
| 42 | `timeout` bounds any single `open` or `get` | `a_slow_open_times_out_within_the_bound`, `a_get_and_a_list_are_bounded_by_the_timeout_too` | break-checked |
| 56, 63 | `NotFound` and `TimedOut` mean what they say | `get_returns_the_value_and_not_found_is_its_own_class`, `a_slow_open_times_out_within_the_bound` | read |
| 58 | `Denied`: wrong passphrase, recovery key or OS user | `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable` (another OS user: hand) | read |
| 60 | `Unreachable`: missing, unreadable, damaged or unsupported format | `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable`, `an_altered_wrapped_key_reads_as_a_wrong_passphrase_and_format_99_as_unsupported` | break-checked |
| 124 | `open` checks the store opens within the timeout and keeps only the config | `a_slow_open_times_out_within_the_bound`, `no_cache_a_rotated_value_is_seen_on_the_next_get` | read |
| 134 | `get` returns the latest value, read fresh | `no_cache_a_rotated_value_is_seen_on_the_next_get` | read |
| 140 | `list`: names, sorted, never a value, read afresh | `list_returns_names_only_and_never_a_value`, `an_open_reader_lists_the_names_of_now_not_of_when_it_opened` | read |

## `src/store.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 5 | JSON file; random data key encrypts entries with XChaCha20-Poly1305; passphrase wrap with Argon2id; nothing readable | `a_store_opens_by_hand_with_argon2id_and_xchacha20_poly1305`, `canary_is_not_in_the_file_in_any_encoding_nor_in_formatting` | read |
| 7 | several wraps in one format | `losing_one_wrap_still_opens_through_another` | read |
| 10 | errors carry a class, never store text, name or value (also `StoreError`) | `errors_never_show_the_canary_or_a_name`, `every_error_class_says_what_to_do_next_and_names_nothing` | read |
| 12 | the wipe is best effort; the allocator may move bytes first |  | states-a-limit |
| 13 | the decrypted payload and the hex text are wiped when dropped | a test would need an allocator probe on internal buffers | UNTESTED |
| 44 | `NotFound` | `put_get_list_describe_round_trip_across_reopen` | read |
| 46 | `WrongPassphrase`, also for an altered wrap | `wrong_passphrase_is_a_named_error`, `an_altered_wrapped_key_reads_as_a_wrong_passphrase_and_format_99_as_unsupported` | break-checked |
| 49 | `Corrupt`: not a store or altered; nothing returned | `every_flipped_byte_of_the_ciphertext_fails_loudly`, `altered_nonce_or_wrap_or_garbage_is_an_error_never_a_value` | read |
| 51 | `UnsupportedFormat` | `altered_nonce_or_wrap_or_garbage_is_an_error_never_a_value` | read |
| 53 | `WrongRecoveryKey`, also for text that is no recovery key | `wrong_recovery_key_is_a_named_error` | read |
| 55 | `OsWrapFailed`: no wrap present, or no such wrap on the platform | `no_wrap_that_opens_is_a_named_error_for_each_kind`, `os_wrap_is_a_named_error_where_unsupported` | read |
| 56 | `OsWrapFailed` for a different user or machine | needs a second user or machine | hand |
| 58, 60 | `AlreadyExists`, `NoSuchStore` | `create_refuses_to_overwrite_and_open_reports_missing` | break-checked |
| 62 | `Conflict`: an import would overwrite and no choice was made | `export_bundle_and_import_are_dry_run_then_explicit` | break-checked |
| 64 | `EmptyPassphrase` | `an_empty_passphrase_creates_nothing` | break-checked |
| 66 | `DuplicateWrap` | `adding_an_empty_or_duplicate_passphrase_changes_nothing` | break-checked |
| 68 | `LastWrap` | `a_removed_wrap_no_longer_opens_and_the_last_one_cannot_be_removed` | break-checked |
| 70 | `BadName` | `bad_names_are_refused` | read |
| 72 | `Io` | `a_directory_is_an_io_error_and_only_a_missing_file_is_no_such_store` | read |
| 74 | `Changed`: the handle is out of date and nothing was written | `a_handle_that_is_out_of_date_is_refused_and_the_other_entry_is_kept`, `a_stale_handle_cannot_delete` | break-checked |
| 77 | `Unsupported` for a `Store` without delete | `a_store_that_does_not_implement_delete_says_unsupported` | read |
| 110 | `EntryInfo` never includes a value | `describe_carries_metadata_but_no_value` | read |
| 113, 115, 119 | `latest` (first put is 1), `versions`, `metadata` of the latest | `put_get_list_describe_round_trip_across_reopen`, `describe_carries_metadata_but_no_value` | read |
| 117 | `updated_unix` is in Unix seconds | `an_entry_is_due_from_the_second_it_is_that_old`, `put_many_returns_each_new_version_and_stamps_a_real_time` | read |
| 119 | metadata must not hold a secret (also `put`, `put_many`) | a rule for callers | design-statement |
| 125 | `put` adds a version and returns its number | `put_get_list_describe_round_trip_across_reopen` | read |
| 126 | metadata is inside the encrypted payload and shown by `describe` | `metadata_is_shown_by_describe_and_is_not_readable_in_the_file` | break-checked |
| 134, 136, 138, 140 | `get`, `get_version`, `list` (sorted), `describe` | `put_get_list_describe_round_trip_across_reopen`, `list_returns_names_only_and_never_a_value` | read |
| 142 | `delete` removes all versions, returns the last number, a later `put` continues; default is `Unsupported` | `delete_removes_the_entry_and_no_value_remains_in_the_store`, `a_put_after_a_delete_continues_after_the_last_version`, `a_store_that_does_not_implement_delete_says_unsupported` | read |
| 155, 157, 159 | `Refuse`, `Keep`, `Replace` | `export_bundle_and_import_are_dry_run_then_explicit` | break-checked |
| 163 | `ImportItem`: a name, `exists`, `versions`, never a value | `export_bundle_and_import_are_dry_run_then_explicit` | read |
| 177, 180, 182 | `ImportReport` counts | `export_bundle_and_import_are_dry_run_then_explicit`, `a_store_that_never_deleted_has_no_deleted_field_and_import_does_not_reuse_numbers` | read |
| 186 | `Inspection` holds no secret: format, wrap kinds and costs | `inspect_refuses_a_file_whose_nonce_or_ciphertext_is_not_hex`, `canary_is_not_in_the_file_in_any_encoding_nor_in_formatting` | read |
| 195 | the Argon2id costs are recorded in the file | `a_store_opens_by_hand_with_argon2id_and_xchacha20_poly1305` | read |
| 207 | default cost 64 MiB, 3 passes, 1 lane (above the OWASP floor) | `the_default_key_derivation_cost_is_64_mib_three_passes_one_lane`, `the_key_derivation_floor_is_exactly_19_mib_and_two_passes` | break-checked |
| 301, 304, 306, 308 | `Tombstone`: name, last version, time in Unix seconds, never a value | `delete_removes_the_entry_and_no_value_remains_in_the_store`, `a_delete_record_gives_the_time_of_the_delete_in_unix_seconds` | read |
| 372 | OS wrap: Windows always, macOS and Linux with `os-keystore` | `os_wrap_round_trips_and_a_wrong_item_does_not_open`, `os_wrap_is_a_named_error_where_unsupported` (macOS and Linux run in CI only) | read |
| 384, 386, 388 | `Unlock`: passphrase, recovery key, or the OS | `recovery_key_opens_and_is_not_in_the_file`, `os_wrap_opens_for_this_user_with_no_password` | read |
| 531 | one file, opened with a passphrase | `put_get_list_describe_round_trip_across_reopen` | read |
| 549 | `create` makes a new store and refuses to overwrite | `create_refuses_to_overwrite_and_open_reports_missing` | break-checked |
| 555, 584 | `create_with_params`, `open` | `put_get_list_describe_round_trip_across_reopen` | read |
| 589 | any wrap opens the same data key; losing one does not lose the store | `losing_one_wrap_still_opens_through_another`, `adding_a_wrap_keeps_entries_and_the_same_data_key` | read |
| 629 | the recovery key is returned once and stored nowhere readable | `recovery_key_opens_and_is_not_in_the_file` | read |
| 630 | whoever holds the key holds the store |  | states-a-limit |
| 647 | the OS wrap opens with no password (DPAPI; Keychain and Secret Service with the feature), else `OsWrapFailed` | `os_wrap_opens_for_this_user_with_no_password`, `os_wrap_round_trips_and_a_wrong_item_does_not_open` (macOS and Linux run in CI only) | read |
| 649 | any process of the same user can use the OS wrap |  | states-a-limit |
| 673 | a second passphrase opens the same store; the first keeps working | `a_second_passphrase_opens_the_store_and_the_first_still_does` | read |
| 674 | it has its own salt and the default cost | `a_second_passphrase_wrap_has_the_default_cost_and_its_own_salt` | break-checked |
| 675 | an empty passphrase, or one that already opens the store, is refused | `adding_an_empty_or_duplicate_passphrase_changes_nothing` | break-checked |
| 681 | `add_passphrase_wrap_with_params` | `a_second_passphrase_opens_the_store_and_the_first_still_does` | read |
| 703 | `remove_wrap` stops that way of opening in the new file | `a_removed_wrap_no_longer_opens_and_the_last_one_cannot_be_removed` | read |
| 705 | `.prev` is rewritten without the wrap too | `removal_also_removes_the_wrap_from_the_previous_generation` | break-checked |
| 706 | the last wrap cannot be removed | `a_removed_wrap_no_longer_opens_and_the_last_one_cannot_be_removed` | break-checked |
| 706 | not revocation: an older copy still opens with the removed wrap; replace the secrets | `removal_leaves_an_older_copy_openable_so_it_is_not_revocation` | states-a-limit |
| 736 | `put_many`: all entries in one write or none, store as it was; returns versions in order | `put_many_returns_each_new_version_and_stamps_a_real_time`, `all_names_go_in_one_write_or_none_do`, `apply_secrets_that_cannot_write_leaves_the_store_as_it_was` | break-checked |
| 776 | `wrap_kinds` | `losing_one_wrap_still_opens_through_another` | read |
| 781 | `inspect` needs no unlock and fails for a non-store or unsupported format | `inspect_refuses_a_file_whose_nonce_or_ciphertext_is_not_hex`, `an_altered_wrapped_key_reads_as_a_wrong_passphrase_and_format_99_as_unsupported` | read |
| 809 | `version_info`: time and metadata of a version | `put_many_returns_each_new_version_and_stamps_a_real_time` | read |
| 823 | `export_to` copies every entry, version and metadata; the bundle must be empty | `export_needs_an_empty_bundle_and_import_keeps_times_and_metadata` | break-checked |
| 825 | the bundle is a store file with one passphrase wrap, format in `docs/DESIGN.md` | `one_export_leaves_the_bundle_and_an_empty_prev_and_never_overwrites` (opens with its own passphrase) | read |
| 846 | `plan_import` writes nothing | `export_bundle_and_import_are_dry_run_then_explicit` | read |
| 859 | new names keep versions, numbers, times and metadata | `export_needs_an_empty_bundle_and_import_keeps_times_and_metadata` | break-checked |
| 861 | a deleted name returns as one new version | `a_store_that_never_deleted_has_no_deleted_field_and_import_does_not_reuse_numbers` | read |
| 863 | an existing name is refused, kept or given a new version; nothing deleted; `Refuse` writes nothing | `export_bundle_and_import_are_dry_run_then_explicit`, `import_never_deletes_an_entry_the_bundle_does_not_have` | break-checked |
| 1034 | `deleted`: never a value, never pruned | `a_deleted_record_is_never_pruned_and_the_format_stays_2_while_one_remains` | read |
| 1049 | `drop_previous` removes `.prev`, which held the deleted value; a missing file is fine | `previous_generation_still_holds_the_entry_until_it_is_dropped`, `dropping_the_previous_generation_reports_a_file_that_cannot_be_removed` | break-checked |

## `src/maintain.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 4 | a backup is the store file as it is, no key in it, private to its owner | `backup_is_ciphertext_private_and_never_overwrites`, `backup_is_ciphertext_holds_no_recovery_text_and_restores` | read |
| 5 | `restore` opens and reads every entry first; refuses a backup that does not open | `a_good_backup_checks_and_restores_and_a_flipped_byte_fails_loudly` | break-checked |
| 7 | never replaces a store unless asked, keeping it as `.prev` | `restore_never_replaces_unless_asked_and_keeps_the_old_file` | break-checked |
| 10 | `doctor`: header, and the whole store with an unlock; fixed sentences, no name, value or path | `doctor_reports_fixed_sentences_and_no_value_or_name`, `doctor_reports_in_fixed_sentences_and_fails_on_a_missing_store` | read |
| 13 | export and import are `export_to`, `plan_import`, `apply_import` | `export_bundle_and_import_are_dry_run_then_explicit` | read |
| 21 | `backup` refuses to overwrite; the copy is private | `backup_is_ciphertext_private_and_never_overwrites` | break-checked |
| 33, 36, 38 | `BackupSummary`: counts only | `a_good_backup_checks_and_restores_and_a_flipped_byte_fails_loudly` | read |
| 42 | `check_backup` decrypts everything; a flipped byte fails with a named error | `a_good_backup_checks_and_restores_and_a_flipped_byte_fails_loudly`, `flipped_byte_in_a_backup_is_refused_with_a_typed_error_or_leaves_the_contents` | read |
| 66 | `restore` checks first; needs `replace` over a store; old file kept as `.prev` | `restore_never_replaces_unless_asked_and_keeps_the_old_file`, `a_good_backup_checks_and_restores_and_a_flipped_byte_fails_loudly` | break-checked |
| 95, 97, 99 | the three levels |  | design-statement |
| 107 | `Check::Readable` | `doctor_finds_damage_loose_permissions_and_leftovers` | read |
| 109 | `Check::OwnerOnly` fails a readable-by-others file | `doctor_fails_a_store_file_that_others_can_read` | break-checked |
| 111, 113, 115 | `Wraps`, `Recovery`, `KdfCost` checks | `doctor_reports_fixed_sentences_and_no_value_or_name`, `the_key_derivation_floor_is_exactly_19_mib_and_two_passes`, `a_store_with_no_way_to_open_it_is_a_failure` | read |
| 117, 119, 121 | `PreviousGeneration`, `LeftoverTemp`, `Opens` checks | `doctor_finds_damage_loose_permissions_and_leftovers`, `doctor_reports_fixed_sentences_and_no_value_or_name` | read |
| 125 | a finding's hint is a fixed sentence | `&'static str` (compiler) | design-statement |
| 145 | without an unlock only header, permissions and leftovers are checked | `doctor_reports_fixed_sentences_and_no_value_or_name` | read |

## `src/deliver.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 3 | place, check and say what drifted, never showing a value | `a_hand_edit_is_drift_and_the_report_has_no_value`, `deliver_plan_apply_verify_never_shows_a_value` | read |
| 5 | `File` holds exactly the value; `EnvFile` one line, other lines kept, both owner-only | `plan_then_apply_then_in_sync`, `env_file_keeps_other_lines_and_refuses_unsafe_values`, `delivered_files_are_owner_only_and_loosening_is_reported` | break-checked |
| 8 | targets are copies; the store is the source |  | design-statement |
| 10 | `plan` writes nothing | `plan_then_apply_then_in_sync` | read |
| 11 | `apply` writes atomically; a failed write keeps the old content | `a_failed_target_stays_stale_and_the_rest_proceed` | read |
| 13 | `verify` gives index and state only | types; `a_hand_edit_is_drift_and_the_report_has_no_value` | read |
| 16 | the ledger holds names, paths, versions, never values (also `Ledger`) | `a_missing_name_is_a_store_error_and_the_ledger_holds_no_value` | read |
| 28, 30 | the two target forms | `plan_then_apply_then_in_sync`, `env_file_keeps_other_lines_and_refuses_unsafe_values` | read |
| 34 | `var` is `[A-Za-z_][A-Za-z0-9_]*` | `a_variable_name_must_be_a_plain_identifier` | break-checked |
| 40, 32, 58, 60 | accessors and fields |  | design-statement |
| 64 | `DeliverError` is a class only | `a_failed_target_stays_stale_and_the_rest_proceed`, `each_error_class_has_its_own_fixed_sentence` | read |
| 68 | `Store` for a missing name | `a_missing_name_is_a_store_error_and_the_ledger_holds_no_value` | read |
| 70 | `Io`: an unwritten target is as it was; a failed ledger record leaves the new value | `a_failed_target_stays_stale_and_the_rest_proceed`, `a_ledger_that_cannot_be_written_fails_the_placement_after_the_target_is_written` | break-checked |
| 74 | `ParentMissing`: nothing written | `plan_and_apply_agree_when_the_parent_directory_is_missing` | read |
| 76 | `Unsupported`: line break, non-text byte or bad variable name in an env file | `env_file_keeps_other_lines_and_refuses_unsafe_values`, `a_value_that_is_not_one_line_of_text_is_refused_for_an_env_file` | break-checked |
| 106 | `InSync` | `delivered_files_are_owner_only_and_loosening_is_reported` | break-checked |
| 108 | `Stale` | `rotation_makes_targets_stale_then_apply_updates` | read |
| 110 | `Drifted` | `a_target_holding_an_earlier_placement_than_the_last_is_drifted`, `a_hand_edit_is_drift_and_the_report_has_no_value` | break-checked |
| 113 | `VersionGone` after delete and put again, or an older restore | `a_deleted_name_that_returns_by_put_restore_or_import_is_delivered_again` | read |
| 117, 119, 121 | `Missing`, `LoosePerms`, `Unreadable` | `a_hand_edit_is_drift_and_the_report_has_no_value`, `delivered_files_are_owner_only_and_loosening_is_reported`, `a_directory_in_place_of_a_file_is_an_error_never_taken_for_absence` | read |
| 129, 133 | `Create`, `Unchanged` | `plan_then_apply_then_in_sync` | read |
| 131 | `Update` for a different or a loose target | `rotation_makes_targets_stale_then_apply_updates`, `plan_says_update_for_a_right_value_that_others_can_read` | break-checked |
| 135 | `Blocked`: unreadable entry or missing parent | `plan_says_blocked_when_the_entry_describes_but_cannot_be_read`, `plan_and_apply_agree_when_the_parent_directory_is_missing` | read |
| 149, 152, 154 | `Outcome` | `a_failed_target_stays_stale_and_the_rest_proceed` | read |
| 177 | a missing ledger file is empty | `the_ledger_reports_and_updates_what_was_placed` | read |
| 188 | `entries`: `(name, file:<path> or env:<path>#<VAR>, version)` | `the_ledger_entries_describe_targets_as_file_and_env` | break-checked |
| 359 | `plan` reads store and targets, writes nothing | `plan_then_apply_then_in_sync` | read |
| 380 | atomic write, ledger after success, failures leave others going; ledger failure leaves the target written | `a_failed_target_stays_stale_and_the_rest_proceed`, `a_ledger_that_cannot_be_written_fails_the_placement_after_the_target_is_written` | break-checked |
| 406 | `verify`: in order, never a value | `plan_then_apply_then_in_sync`, `a_hand_edit_is_drift_and_the_report_has_no_value` | read |

## `src/cloudflare.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 4, 8, 11, 13 | Cloudflare's documented API: list gives names; one bulk write, all or nothing, 100 at most; permissions | Cloudflare's behaviour; the README records the one live run | hand |
| 15 | `verify` says set or unset, never equality; the ledger tells current from stale | `verify_says_set_or_unset_and_stale_after_rotation_and_never_a_value` | read |
| 19 | the token goes only in the `Authorization` header | `apply_sends_the_value_only_in_the_body_and_the_token_only_in_the_header` | break-checked |
| 20 | a value goes only in the request body | `apply_sends_the_value_only_in_the_body_and_the_token_only_in_the_header`, `a_secret_value_is_in_no_request_head` | break-checked |
| 21 | errors never carry response text (also `CloudflareError`: class only) | `neither_the_log_nor_any_error_holds_the_token_or_a_value`, `a_read_only_token_passes_the_check_but_a_rejected_write_records_nothing` (the enum has no text field) | read |
| 30 | 100 operations in one request | `exactly_the_most_secrets_one_request_may_carry_is_sent_and_one_more_is_not`, `unusable_names_and_too_many_secrets_are_refused_without_a_request` | break-checked |
| 37 | `Denied` for 401/403, before any value leaves | `a_token_without_scope_is_denied_before_any_value_leaves` | break-checked |
| 39, 43, 45 | `NotFound` (404), `Unreachable`, `TimedOut` | `server_errors_unreachable_and_timeouts_are_their_own_classes` | read |
| 41 | `RateLimited` for 429 | `server_errors_unreachable_and_timeouts_are_their_own_classes`; "nothing was changed" is Cloudflare's behaviour (hand) | read |
| 47 | `Rejected`; nothing recorded | `a_refused_write_records_nothing_in_the_ledger`, `a_rejected_write_leaves_the_ledger_alone_so_the_next_plan_still_sends`, `server_errors_unreachable_and_timeouts_are_their_own_classes` | read |
| 49 | `Unsupported`: bad variable, non-text value, more than 100 | `unusable_names_and_too_many_secrets_are_refused_without_a_request` | break-checked |
| 52 | `Store` for a missing name | `a_name_the_store_lacks_is_the_store_error` | break-checked |
| 54 | `Ledger` | `a_ledger_that_cannot_be_written_is_an_error_after_the_secrets_were_sent` | break-checked |
| 82 | `CloudflareWorker` holds no token | no such field (compiler) | design-statement |
| 92 | `new`: public API, 30 s per call | `a_new_worker_is_at_cloudflares_api_with_30_seconds_a_call` | break-checked |
| 102 | `with_base_url` is for a test server, not production | advice | design-statement |
| 108 | `with_timeout` rounds up to whole seconds | `a_timeout_is_rounded_up_to_whole_seconds` | break-checked |
| 132 | `list` returns names only | `verify_says_set_or_unset_and_stale_after_rotation_and_never_a_value` (return type is names) | read |
| 156 | `put_all`: one request for all | `apply_sends_the_value_only_in_the_body_and_the_token_only_in_the_header`; all-or-nothing and the permission are Cloudflare's (hand) | read |
| 243 | `Mapping` |  | design-statement |
| 266 | `cf::plan` writes nothing and fails if the token cannot list | `plan_apply_and_read_back_send_the_value_once_and_show_none`, `a_refused_token_fails_the_plan_with_its_class_and_sends_no_value` | read |
| 284 | `cf::apply` sends what is unset or not the latest in one request; records only after acceptance; returns the count | `a_refused_write_records_nothing_in_the_ledger`, `a_failed_rotation_stays_stale_and_the_next_apply_completes_it`, `a_read_only_token_passes_the_check_but_a_rejected_write_records_nothing`, `a_ledger_that_cannot_be_written_is_an_error_after_the_secrets_were_sent` | break-checked |
| 318 | `cf::verify`: `InSync`, `Missing`, `Stale`; `Stale` also for a ledger ahead of a restored store | `verify_says_set_or_unset_and_stale_after_rotation_and_never_a_value`, `a_ledger_ahead_of_an_older_restored_store_is_stale` | break-checked |

## `src/installer.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 4 | pre-1.0; ships since 0.1.0 |  | design-statement |
| 6 | the library never asks, prints or logs | `the_library_never_prints_or_logs` (printing and logging; asking: no input read in the library, read only) | break-checked |
| 9 | reports carry paths, counts, classes, never a value | `the_worked_example_installs_from_nothing_and_a_second_run_changes_nothing` | read |
| 11 | written at `PATH.pending`; key returned once; `PATH` only after the typed-back key opens it | `a_new_store_exists_only_after_the_typed_back_key_opens_it` | break-checked |
| 25 | `Exists`: an existing store is never replaced | `confirm_recovery_never_replaces_a_store_that_appeared_meanwhile` | break-checked |
| 27 | `StalePlan` | `a_plan_made_before_the_store_appeared_is_refused` | break-checked |
| 29 | `OsWrapUnavailable` | `the_os_bound_wrap_is_refused_not_silently_dropped_elsewhere` (Linux CI) | read |
| 31, 33, 35, 37, 39 | the other `InstallError` classes | `a_new_store_exists_only_after_the_typed_back_key_opens_it`, `an_empty_passphrase_writes_nothing`, `a_file_that_is_not_a_store_is_refused_and_left_alone`, `discarding_pending_files_ignores_absent_ones_but_reports_a_real_failure` | read |
| 78 | `pending_path` | `a_new_store_exists_only_after_the_typed_back_key_opens_it` | break-checked |
| 93, 95, 97, 99 | `StoreProbe` states | `a_new_store_exists_only_after_the_typed_back_key_opens_it`, `an_existing_store_is_used_never_duplicated_and_left_byte_for_byte`, `a_file_that_is_not_a_store_is_refused_and_left_alone` | read |
| 103 | `probe_store` needs no unlock | `a_new_store_exists_only_after_the_typed_back_key_opens_it` | read |
| 122, 124 | `Create`: passphrase, recovery, and OS wrap if asked | `a_new_store_exists_only_after_the_typed_back_key_opens_it`, `the_os_bound_wrap_is_added_when_asked` | read |
| 127 | the unfinished file holds none of our secrets; discarded, then create | `an_unfinished_run_is_discarded_and_its_key_no_longer_opens_anything` | read |
| 133 | `UseExisting`: nothing written, no second store | `an_existing_store_is_used_never_duplicated_and_left_byte_for_byte` | break-checked |
| 135, 118, 150 | `Refuse`, `action`, `path` | `a_file_that_is_not_a_store_is_refused_and_left_alone` | read |
| 139 | `apply` refuses a changed situation | `a_plan_made_before_the_store_appeared_is_refused` | break-checked |
| 156 | `plan_store` writes nothing | takes the probe, touches no file (read only) | read |
| 157 | no wrap on the platform: the plan refuses | `the_os_bound_wrap_is_refused_not_silently_dropped_elsewhere` (Linux CI) | read |
| 177 | `PendingStore` | `a_new_store_exists_only_after_the_typed_back_key_opens_it` | break-checked |
| 187, 193, 195 | `StoreApplied` variants and fields | `an_existing_store_is_used_never_duplicated_and_left_byte_for_byte`, `a_new_store_exists_only_after_the_typed_back_key_opens_it` | read |
| 191 | the library keeps no copy of the key | `neither_the_key_nor_the_passphrase_is_in_any_file_in_any_form` (files); `PendingStore` has a path only | read |
| 200 | `apply_store` refuses a changed situation; `UseExisting` ignores the passphrase | `a_plan_made_before_the_store_appeared_is_refused`, `an_existing_store_is_used_never_duplicated_and_left_byte_for_byte` | break-checked |
| 244 | `discard_pending` removes `.pending` and its `.prev` | `discard_pending_removes_the_pending_previous_generation_too` | break-checked |
| 245 | a store at `PATH` is never touched | `discarding_never_touches_a_real_store` | break-checked |
| 258 | a wrong key leaves the pending file and no `PATH` | `a_new_store_exists_only_after_the_typed_back_key_opens_it` | break-checked |
| 274, 277, 279, 283 | `read_back_store`: wrap kinds and entry count | `a_new_store_exists_only_after_the_typed_back_key_opens_it` | read |
| 293 | `PLAIN_WORDS` is DESIGN 8.2 with `{protection}` | `the_plain_words_are_design_8_2_word_for_word` | read |
| 298 | `plain_words` fills it | `the_plain_words_are_design_8_2_word_for_word` | read |

## `src/secrets_step.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 7 | given or generated; a generated value is never returned | `a_generated_key_is_32_random_bytes_in_padded_base64_and_never_returned` | read |
| 9 | never asks, prints or logs | `the_library_never_prints_or_logs` (printing and logging) | break-checked |
| 9 | plans, reports, errors never carry a value | `a_typed_value_appears_in_no_plan_report_error_or_the_store_file` | break-checked |
| 12 | a re-run changes nothing unless rotation is asked; one atomic write | `a_rerun_keeps_what_is_there_and_writes_nothing`, `all_names_go_in_one_write_or_none_do` | break-checked |
| 20, 24, 26 | base64 with padding, lower-case hex | `a_generated_key_is_32_random_bytes_in_padded_base64_and_never_returned`, `base64_matches_the_standard_vectors` | read |
| 30, 32, 34, 36 | `Source`; at least 1 byte | `empty_values_duplicates_and_zero_lengths_are_refused`, `a_generated_key_is_32_random_bytes_in_padded_base64_and_never_returned` | read |
| 49 | `rotate`; `false` keeps | `rotation_adds_a_version_and_deletes_nothing`, `a_rerun_keeps_what_is_there_and_writes_nothing` | break-checked |
| 57, 59, 61 | `Add`, `Keep`, `AddVersion` | `a_rerun_keeps_what_is_there_and_writes_nothing`, `rotation_adds_a_version_and_deletes_nothing` | break-checked |
| 69 | `StalePlan` | `a_stale_plan_is_refused_and_writes_nothing` | break-checked |
| 71, 73, 75 | `EmptyValue`, `DuplicateName`, `BadName` | `empty_values_duplicates_and_zero_lengths_are_refused`, `all_names_go_in_one_write_or_none_do` | break-checked |
| 77 | `Io`: the store is as it was | `apply_secrets_that_cannot_write_leaves_the_store_as_it_was` | break-checked |
| 104, 112, 118 | the probe: names and latest versions | `a_typed_value_appears_in_no_plan_report_error_or_the_store_file`, `a_stale_plan_is_refused_and_writes_nothing` | read |
| 129 | a plan never shows its values | `a_typed_value_appears_in_no_plan_report_error_or_the_store_file` | break-checked |
| 136 | `actions` in request order | `a_rerun_keeps_what_is_there_and_writes_nothing` | read |
| 153 | `plan_secrets` writes nothing | takes no store (signature) | design-statement |
| 182, 185, 187, 189 | counts | `rotation_adds_a_version_and_deletes_nothing`, `a_rerun_keeps_what_is_there_and_writes_nothing` | read |
| 193 | one atomic write; nothing to add writes nothing; on failure as it was | `a_rerun_keeps_what_is_there_and_writes_nothing`, `apply_secrets_that_cannot_write_leaves_the_store_as_it_was`, `a_stale_plan_is_refused_and_writes_nothing` | break-checked |
| 233, 238, 240, 244 | `read_back_secrets`: version and non-empty, no value | `a_typed_value_appears_in_no_plan_report_error_or_the_store_file` | read |

## `src/place_step.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 7 | same four calls; fingerprint is each placement's state | `plan_apply_and_read_back_place_every_value_and_show_none`, `a_target_changed_after_the_plan_is_refused_and_nothing_is_written`, `a_new_version_that_changes_no_state_does_not_make_a_place_plan_stale` | break-checked |
| 10 | never asks, prints or logs | `the_library_never_prints_or_logs` (printing and logging) | break-checked |
| 10 | carries names, indexes, versions, classes, never a value | `plan_apply_and_read_back_place_every_value_and_show_none` | read |
| 11 | the `cloudflare` submodule needs the feature | CI job "Default build has no HTTP or TLS stack" | read |
| 21 | `StalePlan` | `a_target_changed_after_the_plan_is_refused_and_nothing_is_written`, `a_new_version_that_changes_no_state_does_not_make_a_place_plan_stale` | break-checked |
| 33, 42, 52 | probe and actions, no value | `plan_apply_and_read_back_place_every_value_and_show_none` | read |
| 57 | `is_noop` | `a_rerun_writes_nothing_and_a_new_version_updates_only_what_changed` | read |
| 63 | `plan_place` reads, writes nothing | `plan_apply_and_read_back_place_every_value_and_show_none` | read |
| 74, 77, 79 | counts | `a_rerun_writes_nothing_and_a_new_version_updates_only_what_changed` | read |
| 81 | a failed write leaves its target | `one_failing_placement_leaves_its_target_alone_and_the_others_go_on`, `a_ledger_that_cannot_be_written_fails_the_placement_after_the_target_is_written` | break-checked |
| 86 | states compared only; a change that keeps them is not seen | `a_target_changed_after_the_plan_is_refused_and_nothing_is_written`, `a_new_version_that_changes_no_state_does_not_make_a_place_plan_stale` | break-checked |
| 90 | an unchanged target's file is not touched; one failure does not stop others | `apply_place_does_not_touch_a_file_that_needs_nothing`, `one_failing_placement_leaves_its_target_alone_and_the_others_go_on` | break-checked |
| 119 | `read_back_place`: one state each | `plan_apply_and_read_back_place_every_value_and_show_none` | read |
| 131 | Worker probe: set, unset, stale; never the value | `plan_apply_and_read_back_send_the_value_once_and_show_none`, `a_rerun_sends_nothing_and_a_new_version_sends_only_that` | read |
| 134 | the token is never in a plan, report or error | `plan_apply_and_read_back_send_the_value_once_and_show_none`, `a_refused_token_fails_the_plan_with_its_class_and_sends_no_value` | read |
| 146 | Worker `StalePlan` | `a_worker_changed_after_the_plan_is_refused_and_nothing_is_sent` | read |
| 148 | nothing is sent after a refusal | `a_refused_token_fails_the_plan_with_its_class_and_sends_no_value` | read |
| 171, 183, 192, 197 | probe, actions, `is_noop` | `a_rerun_sends_nothing_and_a_new_version_sends_only_that` | read |
| 204 | `plan_cloudflare` sends no value; fails if the token cannot list | `plan_apply_and_read_back_send_the_value_once_and_show_none`, `a_refused_token_fails_the_plan_with_its_class_and_sends_no_value` | read |
| 221, 224, 226 | counts | `a_rerun_sends_nothing_and_a_new_version_sends_only_that` | read |
| 231 | one request; ledger only after acceptance | `a_refused_write_records_nothing_in_the_ledger`, `a_rejected_write_leaves_the_ledger_alone_so_the_next_plan_still_sends` | break-checked |
| 252 | `read_back_cloudflare` | `plan_apply_and_read_back_send_the_value_once_and_show_none` | read |

## `src/prompt.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 4 | prompt on stderr, answer read from the terminal with echo off, never in a pipe or log | needs a terminal | hand |
| 6 | no terminal: no prompt, no fallback | `the_real_prompt_refuses_without_a_terminal`, `asking_needs_a_terminal_on_both_ends`, `with_no_terminal_and_no_option_nothing_is_read_from_the_environment` | break-checked |
| 12, 15, 17, 19, 21 | `AskError` classes | `a_mismatch_or_empty_new_passphrase_is_refused`, `a_failing_terminal_is_an_error_not_an_empty_passphrase` | read |
| 27 | `Ask::secret` does not echo | needs a terminal | hand |
| 53 | asked once | `an_existing_passphrase_is_asked_once` | read |
| 58 | asked twice; refused if different or empty | `a_new_passphrase_is_asked_twice_and_must_match`, `a_mismatch_or_empty_new_passphrase_is_refused` | read |
| 71 | bundle passphrase asked once | no test (the `export`/`import` terminal path) | UNTESTED |
| 76 | new bundle passphrase asked twice; refused if different or empty | `a_new_bundle_passphrase_is_asked_twice_and_refused_if_it_differs_or_is_empty` | break-checked |

## `src/main.rs`

| L | Claim | Held by | Status |
|---|---|---|---|
| 5 | the command list | `help_lists_every_command_the_readme_names` | read |
| 8 | a value is never an argument, so not in the process list or history | `a_value_is_never_an_argument` | break-checked |
| 10 | `list` prints names only | `put_list_get_rotate` | read |
| 11 | errors are fixed sentences: no name, value or file text | `errors_name_a_class_only`, `a_bad_manifest_names_the_field_and_never_echoes_a_value` | break-checked |
| 12 | `run` passes values by environment; `SECRETANT_PASSPHRASE` removed | `run_gives_the_child_the_value_and_not_the_passphrase` | break-checked |
| 17 | the delivery manifest shape and ledger name | `deliver_says_each_word_and_keeps_a_ledger_beside_the_manifest`, `the_readme_manifest_example_is_a_working_manifest` | read |
| 21 | the Cloudflare manifest shape; set, unset, stale | `plan_apply_and_verify_run_end_to_end_with_exact_lines_and_no_canary`, `every_cloudflare_word_and_error_is_its_own` | read |
| 23 | by default asked on the terminal without echo; `put`/`rotate` ask the value so | needs a terminal | hand |
| 25 | no silent fallback | `with_no_terminal_and_no_option_nothing_is_read_from_the_environment` | break-checked |
| 26 | `--passphrase-stdin`, `--recovery-stdin`: first line | `passphrase_from_stdin_is_still_available_when_asked_for`, `recovery_key_opens_the_store` | read |
| 27 | `--os` unlocks with the operating system; `--passphrase-env` only by name | `init_add_os_makes_a_wrap_that_the_os_flag_opens`, `with_no_terminal_and_no_option_nothing_is_read_from_the_environment` | break-checked |
| 29 | `--store`, else `SECRETANT_STORE`, else per user (also `--help` for `--store`) | `the_store_flag_beats_secretant_store_which_is_used_without_it`, `the_default_store_follows_the_environment_in_order` | break-checked |
| 47 | (`--help` long text) first of the four options in order | `of_several_unlock_options_the_first_in_the_documented_order_is_used` | break-checked |
| 50 | (long text) value from stdin or terminal; parse error is one fixed sentence, echoes nothing | `a_value_is_never_an_argument`, `help_and_version_work_and_a_mistake_is_one_fixed_sentence` | break-checked |
| 57 | (`--help`) about line |  | design-statement |
| 63 | (help) `--passphrase-stdin` | `passphrase_from_stdin_is_still_available_when_asked_for` | read |
| 66 | (help) `--recovery-stdin` | `recovery_key_opens_the_store` | read |
| 69 | (help) `--os` | `init_add_os_makes_a_wrap_that_the_os_flag_opens` (Windows; others in CI) | break-checked |
| 72 | (help) `--passphrase-env` | `put_list_get_rotate` | read |
| 94 | (help) `init` asks twice on a terminal | `a_new_passphrase_is_asked_twice_and_must_match`; the terminal itself is hand | read |
| 96 | (help) `--recovery` | `recovery_key_opens_the_store`, `a_recovery_key_is_added_only_at_init` | read |
| 99 | (help) `--add-os` | `init_add_os_makes_a_wrap_that_the_os_flag_opens` (Windows; others in CI) | break-checked |
| 103 | (help) `put`: asked without echo or read from stdin | `put_list_get_rotate`; asked: hand | read |
| 105 | (help) `rotate` | `put_list_get_rotate` | read |
| 107, 110 | (help) `get`, `--version` | `put_list_get_rotate` | read |
| 114, 116 | (help) `list`, `--deleted` | `delete_needs_the_name_typed_back_and_prints_no_value`, `a_delete_record_gives_the_time_of_the_delete_in_unix_seconds` | read |
| 120 | (help) `delete`: name typed back or `--confirm` | `delete_needs_the_name_typed_back_and_prints_no_value` | break-checked |
| 123 | (help) `--confirm` | `delete_needs_the_name_typed_back_and_prints_no_value` | break-checked |
| 126 | (help) `--purge-previous` | `delete_needs_the_name_typed_back_and_prints_no_value` | read |
| 130, 132, 134 | (help) `run` | `init_prints_nothing_put_prints_the_version_and_run_takes_several_names` | read |
| 138 | (help) `backup` needs no unlock | `with_no_terminal_the_commands_that_need_an_unlock_stop_and_backup_does_not` | read |
| 140 | (help) `restore-test` prints counts | `restore_test_says_the_backup_opens_and_counts_what_it_holds` | read |
| 142 | (help) `restore` needs `--replace`; old file kept | `restore_says_what_it_did_keeps_the_old_file_as_prev_and_brings_back_a_deleted_entry` | read |
| 148, 150 | (help) `doctor`, `--header-only` | `with_no_terminal_the_commands_that_need_an_unlock_stop_and_backup_does_not`, `doctor_prints_one_level_per_line_and_exits_1_only_on_fail` | read |
| 154 | (help) `export` | `one_export_leaves_the_bundle_and_an_empty_prev_and_never_overwrites` | read |
| 160 | (help) `import` is a dry run; deletes nothing | `export_and_import_dry_run_apply_and_conflicts`, `import_never_deletes_an_entry_the_bundle_does_not_have` | read |
| 170 | (help) `cloudflare` prints names and states, never values | `plan_apply_and_verify_run_end_to_end_with_exact_lines_and_no_canary` | read |
| 172 | (help) `deliver` prints names and states, never values | `deliver_plan_apply_verify_never_shows_a_value` | read |

## `README.md` rows beyond `docs/CLAIMS.md`

Line numbers are `README.md` at `f5bb2bb`.

| L | Claim | Held by | Status |
|---|---|---|---|
| 3 | the product: an encrypted file store with versions, a read API, a command line, delivery | summary of the rows of `docs/CLAIMS.md` | design-statement |
| 5-7 | owner-private and encrypted at rest | `store_file_is_owner_only_on_unix`, `store_file_acl_names_only_the_current_user`, `a_store_opens_by_hand_with_argon2id_and_xchacha20_poly1305` | read |
| 5-7 | no defence against the same user; no recovery path of ours |  | states-a-limit |
| 9 | minimum Rust 1.95; ConfigurAnt schema; `os-keystore` wraps and the `systemd-creds` fallback | CI MSRV job, `tests/own_schema.rs`, the os-store probe workflow jobs | read |
| 13 | the example needs `tempfile` | doctest dependency | design-statement |
| 22 | lines starting `# ` are hidden on rendered pages | rustdoc rendering | hand |
| 32 | `FileStore::create` has safe defaults | `the_default_key_derivation_cost_is_64_mib_three_passes_one_lane` | break-checked |
| 93 | `--passphrase-stdin` works for `init`; `--recovery-stdin` opens the store | `passphrase_from_stdin_is_still_available_when_asked_for`, `recovery_key_opens_the_store` | read |
| 99 | the library calls do not read `SECRETANT_EGRESS_ALLOW` |  | UNTESTED |
| 99 | it is not a firewall |  | states-a-limit |
| 100 | `MSYS_NO_PATHCONV=1` also stops the rewrite of the store path; `sh -c` needs neither |  | hand |
| 115 | docs.rs does not show the service guide |  | hand |
| 121 | backup and bundle commands take the same `--store` and unlock flag | `with_no_terminal_the_commands_that_need_an_unlock_stop_and_backup_does_not` | read |
| 124 | the destination's parent directory must exist, else `a file operation failed` | `backup_never_overwrites_needs_its_directory_and_says_what_it_did` | read |
| 125-126 | `restore` and `export` print their counts; `export` takes the next input line as bundle passphrase | `restore_says_what_it_did_keeps_the_old_file_as_prev_and_brings_back_a_deleted_entry`, `one_export_leaves_the_bundle_and_an_empty_prev_and_never_overwrites` | read |
| 129 | a passphrase-only store gets `warn` lines | `doctor_prints_one_level_per_line_and_exits_1_only_on_fail` | read |
| 136 | a text search cannot show the entry in `.prev` | the file is ciphertext | design-statement |
| 140 | `Store::delete`, `FileStore::deleted`, `drop_previous` | `tests/delete.rs` | read |
| 147 | backup, restore, doctor, bundles, delivery and ledger | summary of the rows of `docs/CLAIMS.md` | design-statement |
| 148, 165 | the installer modules may change in any 0.x release |  | design-statement |
| 149 | Cloudflare delivery is tested against a fake of the documented API | `tests/cloudflare.rs` | read |
| 150 | `secretant-mcp`: tools, gate, approval, audit trail | the `secretant-mcp` rows of `docs/CLAIMS.md` | read |
| 154 | a refused placement carries a fixed `hint` | `the_readme_lists_every_status_word` | read |
| 158 | CI never calls the live service | CI configuration | design-statement |
| 159 | no audit of who read a secret |  | states-a-limit |
| 160 | OS wraps need Windows or `os-keystore`; `systemd-creds` 256+ | CI os-store jobs | read |
| 161 | an open store sees the file as of its open; two saves at one instant can race | `a_handle_that_is_out_of_date_is_refused_and_the_other_entry_is_kept` (the refusal); the race is a limit | states-a-limit |
| 162 | no defence against the same user |  | states-a-limit |
| 163 | the no-echo prompt is not tested on a real terminal in CI |  | states-a-limit |
| 164 | no web interface or remote vaults |  | states-a-limit |
| 167-169 | a change to the package count goes in the same pull request | process rule | design-statement |
| 171 | licence MIT OR Apache-2.0 | the manifest and licence files | design-statement |

## The hand breaks

Each was applied alone, the named test was seen to fail by name, and `src/` was restored (`git diff --stat src/` empty).
One break can stand for several rows that cite its test; a `break-checked` row does not mean every clause of it was broken.

| Break | File | What was broken |
|---|---|---|
| N1 | `src/place_step.rs` | a `println!` added to the library |
| N2 | `src/deliver.rs` | ledger recorded before the target is written |
| N3 | `src/deliver.rs` | any older version reads as stale |
| N4 | `src/deliver.rs` | NUL and CR accepted in an env value |
| N5 | `src/deliver.rs` | env ledger key format changed |
| N6 | `src/deliver.rs` | a loose target planned as unchanged |
| N7 | `src/place_step.rs` | unchanged targets written again |
| N8 | `src/place_step.rs` | a new version alone makes the plan stale |
| N9 | `src/installer.rs` | `confirm_recovery` replaces an existing store |
| N10 | `src/installer.rs` | `discard_pending` leaves `.pending.prev` |
| N11 | `src/store.rs` | default passes 3 -> 2 |
| N12 | `src/store.rs` | second wrap uses the floor cost |
| N13 | `src/store.rs` | metadata written in clear |
| N14, N14b | `src/store.rs` | full bundle accepted; import stamps the current time |
| N15, N15b | `src/store.rs, src/read.rs` | altered wrap reads as corrupt; unsupported format reads as not found |
| N16 | `src/store.rs` | `put_many` does not roll back |
| N17 | `src/maintain.rs` | any existing file counts as private |
| N18 | `src/main.rs` | `SECRETANT_STORE` beats `--store` |
| N19 | `src/main.rs` | `--passphrase-env` beats `--os` |
| N20 | `src/main.rs` | `--add-os` ignored |
| N21 | `src/cloudflare.rs` | timeout rounded down |
| N22 | `src/cloudflare.rs` | default timeout 60 s |
| N23 | `src/cloudflare.rs` | values copied into a request header |
| N24 | `src/cloudflare.rs` | a missing token name reads as rejected |
| N25 | `src/cloudflare.rs` | ledger failure ignored |
| N26 | `src/cloudflare.rs` | a ledger ahead of the store reads as in sync |
| N27 | `src/prompt.rs` | bundle passphrase mismatch accepted |
| M1 | `src/cloudflare.rs` | token in a second header |
| M3b | `src/cloudflare.rs` | ledger recorded before Cloudflare accepts |
| M4 | `src/cloudflare.rs` | 401/403 read as rejected |
| M5 | `src/cloudflare.rs` | token with whitespace accepted |
| M6 | `src/cloudflare.rs` | 101 secrets accepted |
| M7, M7b | `src/store.rs` | owner-only restriction skipped |
| M8 | `src/deliver.rs` | `.` accepted in a variable name |
| M14 | `src/installer.rs` | new store written straight at `PATH` |
| M15 | `src/installer.rs` | typed-back key not checked |
| M16, M16b | `src/installer.rs` | stale plan accepted; existing store planned for creation |
| M19 | `src/installer.rs` | `discard_pending` removes `PATH` |
| M20, M20b, M20c, M20d | `src/secrets_step.rs` | values in the plan's `Debug`; keep becomes add; stale plan accepted; empty value accepted |
| M21 | `src/place_step.rs` | stale place plan accepted |
| M23, M23b, M23c, M23d, M23e | `src/store.rs` | empty passphrase, overwrite, over-bound cost, duplicate wrap, last wrap removal allowed |
| M23f, M23g, M23h, M23i, M23j | `src/store.rs` | `.prev` keeps a removed wrap; stale handle writes; fixed nonce; conflict overwritten; `drop_previous` does nothing |
| M24, M24b, M24c | `src/value.rs` | `Debug` shows the value; `Clone` added; a copy left unwiped |
| M25, M25b | `src/read.rs` | path in `Debug`; timeout not applied |
| M26, M26b, M26c | `src/maintain.rs` | backup overwrites; restore replaces unasked; restore skips the check |
| M27, M27b, M27c, M27d | `src/main.rs` | empty passphrase accepted; fallback to the variable; passphrase left in the child; wrong name deletes |
| M27e, M27f, M27g | `src/main.rs` | usage error echoes arguments; manifest error echoes values; `put` takes a value argument |

`a_refused_write_records_nothing_in_the_ledger` checks against a fake that lists secrets, so it sees a ledger recorded too early.
