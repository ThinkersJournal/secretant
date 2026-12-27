# README claims and the tests that hold them

Made 2026-12-25 by reading; nothing here was run for this list. Base: `9571ccc`. Tests on branches not yet in that base are marked
(`d46`, `d48`: `lane/secretant-d46`, `-d48`; `new`: this branch; six passed at `4ca621b` and three at `b3b52f3`, and each failed by name under a deliberate break, 2026-12-25). `L` is the line of `README.md` at the base.

**UNTESTED** means a test could hold the sentence and none does. **hand** means it needs a terminal, a shell or a release that CI does not have.

## `README.md`

| L | Claim | Test by name |
|---|---|---|
| 9 | minimum Rust 1.95 | CI job "Builds on the declared minimum Rust version" |
| 13-18 | `cargo add` lines | hand |
| 20 | features stay off unless asked for | CI job "Default build has no HTTP or TLS stack" |
| 24-42 | the ten-line example | doctest (`src/lib.rs` includes the README) |
| 47 | `init` on a terminal asks twice | `a_new_passphrase_is_asked_twice_and_must_match` |
| 47 | ... with no echo | hand |
| 48-50 | `--passphrase-env` is read only when named; `run` puts the value in the child's environment | `with_no_terminal_and_no_option_nothing_is_read_from_the_environment`, `run_gives_the_child_the_value_and_not_the_passphrase` |
| 53, 97 | Git Bash: `cmd //c`, or `MSYS_NO_PATHCONV=1` | hand |
| 55-90 | `Changed`, then open again and repeat | doctest; `a_handle_that_is_out_of_date_is_refused_and_the_other_entry_is_kept` |
| 93 | `init` prints nothing; makes the parent directory | `init_prints_nothing_put_prints_the_version_and_run_takes_several_names`, `init_makes_the_parent_directory` (d46) |
| 93 | recovery key once on stdout, reminder on stderr; key line first, value after | `init_recovery_reminds_on_stderr_and_the_value_follows_the_key_on_stdin` (d46) |
| 93 | a recovery key is added only at `init` | `a_recovery_key_is_added_only_at_init` (new) |
| 93 | `.prev`: at once after `--recovery`/`--add-os`, else after the first change | `the_previous_generation_is_there_at_once_after_init_with_a_second_wrap` (d46) |
| 93 | a value as an argument is "wrong usage" | `a_value_is_never_an_argument`, `help_and_version_work_and_a_mistake_is_one_fixed_sentence` |
| 94 | `put`, `rotate` print `version N`; `get` has no newline; `--version` | `put_list_get_rotate` |
| 94 | `run` takes several names; exits with the program's status | `init_prints_nothing_put_prints_the_version_and_run_takes_several_names`, `run_passes_the_childs_exit_code` |
| 95 | which store file is used | `the_default_store_follows_the_environment_in_order` |
| 96 | empty value refused on the command line; the library accepts one | `an_empty_value_is_refused_by_put_and_rotate_and_changes_nothing`, `the_library_accepts_an_empty_value` (d46) |
| 98 | `create` needs an absent file; writes are on disk at return; `expose` gives bytes | `create_refuses_to_overwrite_and_open_reports_missing`, `put_get_list_describe_round_trip_across_reopen`, `expose_returns_the_exact_bytes` |
| new | `SECRETANT_ROTATE_BY_DAYS`: doctor warns per due entry, exit status unchanged; unset off; not a number is wrong usage | `doctor_names_each_entry_that_is_due_and_still_exits_0`, `doctor_says_nothing_about_rotation_when_nothing_is_due_or_unset`, `a_value_that_is_not_a_number_of_days_is_wrong_usage`, `an_entry_is_due_from_the_second_it_is_that_old` (header only: `header_only_doctor_lists_no_entry_as_due`) |
| new | `SECRETANT_KEYWRAP_METHODS` limits `init`, never adds a wrap | `a_recovery_key_or_os_wrap_that_is_not_listed_is_refused_and_nothing_is_created`, `a_list_without_passphrase_refuses_init_which_always_makes_that_wrap`, `a_listed_method_is_allowed`, `listing_a_method_never_adds_it`, `a_name_that_is_not_a_method_is_wrong_usage` |
| new | `SECRETANT_DELIVERY_TARGETS` limits where `deliver` writes and names no target; unset changes nothing; `verify` not limited | `a_write_outside_the_listed_directories_is_refused_and_nothing_at_all_is_written`, `a_path_that_climbs_out_of_a_listed_directory_is_refused`, `a_set_but_empty_list_allows_no_directory`, `listed_directories_and_those_below_them_are_written_and_unset_limits_nothing`, `verify_writes_nothing_so_the_setting_does_not_limit_it` |
| new | `retire` drops only with `--apply`; the setting alone never deletes; latest stays; doctor counts old versions (that `.prev` and backups keep them: hand) | `without_apply_retire_only_says_which_versions_would_go`, `apply_drops_the_old_versions_keeps_the_latest_and_numbering_goes_on`, `a_version_replaced_more_recently_than_the_age_stays`, `retire_without_the_setting_or_for_a_missing_name_is_refused`, `the_setting_alone_never_deletes_on_put_rotate_get_or_doctor`, `doctor_counts_the_versions_that_can_be_retired_and_still_exits_0` |
| new | `SECRETANT_EGRESS_ALLOW` refuses an unlisted host before the store is opened; unset changes nothing | `a_host_that_is_not_listed_is_refused_before_the_store_is_opened`, `a_listed_host_or_an_unset_setting_goes_on_to_the_store` (CI step `cargo test ... --all-features`) |
| 99-106 | the manifest example | `the_readme_manifest_example_is_a_working_manifest`, `env_file_keeps_other_lines_and_refuses_unsafe_values` |
| 108 | native paths; no command prints a value | `a_git_bash_style_path_is_named_as_the_problem_on_windows`, `deliver_plan_apply_verify_never_shows_a_value` |
| 110 | the words, line form, ledger | `deliver_says_each_word_and_keeps_a_ledger_beside_the_manifest`, `a_deleted_name_is_blocked_at_plan_and_every_env_file_line_names_the_variable`, `a_deleted_name_that_returns_by_put_restore_or_import_is_delivered_again`, `a_hand_edit_is_drift_and_the_report_has_no_value`, `deliver_verify_reports_loose_permissions_and_apply_repairs_them` |
| 110 | exit 0 / 1 / 2 | `deliver_exits_0_when_all_is_well_and_1_when_a_placement_is_not` (d48), `help_and_version_work_and_a_mistake_is_one_fixed_sentence` |
| 112 | the service guide is in the package | `the_service_guide_is_in_the_crate_package` (d46) |
| 114 | `--help` lists every command | `help_lists_every_command_the_readme_names` |
| 118 | which commands need an unlock | `with_no_terminal_the_commands_that_need_an_unlock_stop_and_backup_does_not` |
| 120-122 | backup, `restore-test`, restore, never overwrite | `backup_never_overwrites_needs_its_directory_and_says_what_it_did`, `restore_test_says_the_backup_opens_and_counts_what_it_holds` (d46), `restore_says_what_it_did_keeps_the_old_file_as_prev_and_brings_back_a_deleted_entry` |
| 123-124 | export and its two files; the no-terminal message | `one_export_leaves_the_bundle_and_an_empty_prev_and_never_overwrites`, `the_no_terminal_message_lists_the_flags_that_unlock_the_store` (d46) |
| 125 | import: dry run, conflicts, versions, never deletes | `import_lists_what_it_would_do_keep_keeps_yours_and_replace_adds_after_your_last`, `export_and_import_dry_run_apply_and_conflicts`, `a_store_that_never_deleted_has_no_deleted_field_and_import_does_not_reuse_numbers`, `import_never_deletes_an_entry_the_bundle_does_not_have` (d46) |
| 126 | `doctor` lines and exit status; `--header-only` | `doctor_prints_one_level_per_line_and_exits_1_only_on_fail`, `with_no_terminal_the_commands_that_need_an_unlock_stop_and_backup_does_not` |
| 130 | older copies bring an entry back; delivered files are untouched | `a_deleted_name_that_returns_by_put_restore_or_import_is_delivered_again`, `a_deleted_name_is_blocked_at_plan_and_every_env_file_line_names_the_variable` |
| 132 | `delete` on a terminal asks for the name | hand |
| 132 | `--confirm`, what it removes and prints, the refusals | `delete_needs_the_name_typed_back_and_prints_no_value`, `delete_removes_the_entry_and_no_value_remains_in_the_store` |
| 133 | `.prev` holds the entry; `--purge-previous` | `previous_generation_still_holds_the_entry_until_it_is_dropped`, `delete_needs_the_name_typed_back_and_prints_no_value` |
| 133 | a later save writes a `.prev` without it | `the_next_save_after_a_delete_leaves_a_prev_without_the_entry` (new) |
| 134 | the record holds no value; `list --deleted` | `delete_needs_the_name_typed_back_and_prints_no_value` |
| 134 | the record is never pruned | `a_deleted_record_is_never_pruned_and_the_format_stays_2_while_one_remains` (new) |
| 135 | a later `put` continues the numbers; an older backup replaces records too | `a_put_after_a_delete_continues_after_the_last_version`, `restore_says_what_it_did_keeps_the_old_file_as_prev_and_brings_back_a_deleted_entry` |
| 136 | format 2 while any record remains, then 1 | `the_file_says_format_2_only_while_a_deleted_name_is_recorded`, `a_deleted_record_is_never_pruned_and_the_format_stays_2_while_one_remains` (new) |
| 136 | 0.3.5 stops at open | hand |
| 137 | `Unsupported` from a store that cannot delete | `a_store_that_does_not_implement_delete_says_unsupported` |
| 93 | `--passphrase-env` takes no name | `passphrase_env_takes_no_name` (new) |
| 110 | `blocked` and `failed` lines carry a reason; an env-file target ends with `(VAR)` | `a_deleted_name_is_blocked_at_plan_and_every_env_file_line_names_the_variable` (d46) |
| 110 | `plan` says `blocked` for an entry that cannot be read | `plan_says_blocked_when_the_entry_describes_but_cannot_be_read` (d48) |
| new | Cloudflare delivery ran once live on 2026-12-26; the listed cases did not | hand (the run record is private) |
| 137 | `deleted` gives name, last version and the time in Unix seconds | `delete_removes_the_entry_and_no_value_remains_in_the_store`, `a_delete_record_gives_the_time_of_the_delete_in_unix_seconds` (new) |
| 143 | an open reader sees later writes | `no_cache_a_rotated_value_is_seen_on_the_next_get` |
| 141 | `SecretValue`: no `Display`/`Clone`/`Serialize`, silent `Debug`, wiped | `has_no_display_clone_or_serialize`, `debug_shows_nothing`, `a_secret_value_is_zero_when_freed_and_a_plain_vec_is_not` |
| 142 | XChaCha20-Poly1305, Argon2id | `a_store_opens_by_hand_with_argon2id_and_xchacha20_poly1305` (new) |
| 142 | wraps open one key; atomic writes; owner-only file | `adding_a_wrap_keeps_entries_and_the_same_data_key`, `a_reader_never_finds_the_file_absent_or_unreadable_while_another_handle_saves`, `store_file_is_owner_only_on_unix`, `store_file_acl_names_only_the_current_user` |
| 143 | four error classes; timeout on open | `get_returns_the_value_and_not_found_is_its_own_class`, `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable`, `a_slow_open_times_out_within_the_bound` |
| 143 | a timeout on **every** call (`get`, list) | `a_get_and_a_list_are_bounded_by_the_timeout_too` (new) |
| 147 | no tool returns a value | `no_value_in_any_response_log_or_record` |
| 147 | the audit trail: chained, what it records | `calls_are_chained_verify_and_hold_no_value`, `a_record_changed_in_place_makes_the_chain_fail_to_verify` |
| 147 | a failed trail append fails the call; the plain record is still written | `a_failed_trail_append_fails_the_call_and_the_plain_record_is_still_written` (new, feature `audit`) |
| 158 | a second writer is refused | `a_handle_that_is_out_of_date_is_refused_and_the_other_entry_is_kept` |
| 164 | package count; no HTTP or TLS crate | `the_default_dependency_tree_has_the_number_of_packages_the_readme_gives` (d46), CI job "Default build has no HTTP or TLS stack" |
| 99, 101 | the library calls do not read `SECRETANT_DELIVERY_TARGETS` or `SECRETANT_EGRESS_ALLOW` | `library_delivery_does_not_read_delivery_targets`, `library_cloudflare_calls_do_not_read_egress_allow` (feature `test-base-url`) |
| 100 | the dropped values stay in `.prev` until the next change and in an earlier backup | `the_dropped_values_stay_in_prev_until_the_next_change_and_in_an_earlier_backup` |
| 152 | the store crate does not depend on the agent face or its trail | `the_store_crate_depends_on_nothing_of_the_agent_face` |
| 100 | an export bundle made earlier keeps retired values; a dropped version answers `no such entry` | `a_bundle_made_earlier_still_holds_a_retired_version_and_the_store_says_no_such_entry` |
| 130 | a dry-run line counts the bundle's versions; a deleted name comes back as one | `a_dry_run_counts_the_bundles_versions_and_a_deleted_name_comes_back_as_one` |

## `crates/secretant-mcp/README.md`

| Claim | Test by name |
|---|---|
| every status word has a row and a hint | `the_readme_lists_every_status_word` |
| `placed`, `in-sync`, `stale`, `drifted`, `missing`, `version-gone` | `verify_says_in_sync_stale_drifted_and_missing`, `a_name_deleted_and_put_again_verifies_as_version_gone` |
| `loose-perms`, `out-of-scope`, `not-private` | `a_delivered_file_is_owner_only_and_a_loosened_one_is_reported`, `every_call_is_gated_and_the_stand_in_is_named`, `a_placement_that_does_not_check_out_afterwards_removes_a_file_it_created` |
| `bad-path`, `path-not-allowed`, `io` | `a_path_in_the_wrong_case_is_refused_not_matched`, `paths_compare_exact_case_and_long_paths_are_refused_whole`, `a_symlink_or_junction_escape_fails_closed`, `a_name_the_system_cannot_look_up_is_an_io_word_not_a_missing_file` |
| `no-such-name`, `unsupported`, `record-failed`, `bad-request` | `no_value_in_any_response_log_or_record` |
| `store-error` | `a_store_that_cannot_be_read_is_a_store_error_not_a_missing_name`, `a_store_that_cannot_be_opened_fails_the_whole_call_and_places_nothing` (d48) |
| `denied` | `a_build_without_hello_denies_every_delivery`, `through_the_face_an_unplaced_process_delivers_nothing` |
| `denied`, `timed-out`, `approval-unavailable` as the approver answers | `each_refusal_of_the_approver_has_its_own_word` (new) |
| `unreadable` from `verify_placement` for a name the store lacks | `verify_says_unreadable_for_a_name_the_store_lacks` (new) |
| answer shape | `answers_have_the_shape_the_readme_shows` (d48) |
| delivering twice | `delivering_twice_asks_again_and_answers_the_same` (d48) |
| an unknown config key is refused; a cut or altered config does not start | `bad_invocations_fail_closed`, `a_host_config_cut_short_anywhere_is_refused_with_exit_1_and_says_it_is_not_valid`, `a_host_config_with_one_byte_changed_exits_1_without_starting` |
| the server exits at start on a store it cannot open | `the_server_exits_at_start_on_a_store_it_cannot_open` (new, feature `stdio`) |
| every key of `host.json` is required but a root's `agent_unreadable` | `a_host_config_needs_every_key_but_a_roots_agent_unreadable` (feature `stdio`) |
| the ledger and the record are created if missing | `a_ledger_and_a_record_that_are_missing_are_created` |
| the crate is not on crates.io | `this_crate_is_marked_as_never_published` |

## `docs/SERVICE-GUIDE.md`

Added 2026-12-26. `new51`: `tests/service_guide_claims.rs`; each of its three passed and failed by name under a deliberate break (2026-12-26).

| Claim | Test by name |
|---|---|
| `open` checks that the store opens | `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable` |
| every `get` reads the file afresh | `no_cache_a_rotated_value_is_seen_on_the_next_get` |
| every `list` reads the file afresh | `an_open_reader_lists_the_names_of_now_not_of_when_it_opened` (new51) |
| `ReadUnlock::Os` after `add_os_wrap` | `a_service_reads_with_the_os_wrap_and_no_passphrase` (new51, Windows); CI key store jobs on macOS and Linux |
| error classes | `get_returns_the_value_and_not_found_is_its_own_class`, `wrong_unlock_is_denied_and_missing_or_damaged_store_is_unreachable`, `a_slow_open_times_out_within_the_bound` |
| an abandoned worker wipes the value it held | no test of its own |
| a save is an atomic replace | `a_reader_never_finds_the_file_absent_or_unreadable_while_another_handle_saves` |
| a stale handle is refused with `Changed` | `a_handle_that_is_out_of_date_is_refused_and_the_other_entry_is_kept` |
| two saves at the same instant are not caught | no test: it states a limit |
| a missing parent: `plan` and `apply` use the same words | `plan_and_apply_name_a_missing_parent_directory_in_the_same_words` (new51), `plan_and_apply_agree_when_the_parent_directory_is_missing` |
| `SecretValue` has no `Display`, `Clone`, `Serialize`; silent `Debug` | `has_no_display_clone_or_serialize`, `debug_shows_nothing` |
