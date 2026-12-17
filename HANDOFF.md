# SecretAnt lane HANDOFF

Rewritten 2026-12-17 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants.
- main 7e05c3d (0.2.15 per the gate): deps at latest (lane-state 0.39.5, with-secret/user-request 0.19.3), `audit` feature in secretant-mcp, `StoreError::Changed` (a save from an out-of-date FileStore handle is refused), wipe-on-drop test (mutation-checked), 10-line hub card example, coderipper pinned to 0.52.4.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool, so it is not removed (ask before removing).
- Verified since the last HANDOFF: "wiped on drop" now has tests/wipe_on_drop.rs; the Unix owner-only tests (`store::tests::store_file_is_owner_only_on_unix`, `deliver::tests::delivered_files_are_owner_only_and_loosening_is_reported`) run and pass on the ubuntu CI job. Still unverified: the Windows Hello approver is fake-tested only.
- Public-wording rule (PM, 2026-12-17): a finding about a flaw stays in a private note until its fix ships; PR bodies, tests, comments and fragments are neutral from the first push (no "lost", "overwrite", "silent").
- Remote lane/secretant (old, fcbd0a5) is audited safe-to-delete; delete was denied by the classifier: needs the user. Do not delete it yourself.
- TODO: read the advisory `portfolio` job at the pin; disposition any new Medium.

## WAIT
None. This refresh PR (docs only) goes to the gate.

## Next rows (pm-ants audit-rows 2026-12-16)
5 fresh-eyes trial + mutation run on the current version (audit module mutation done); 8 configurant/webhostant re-verification (check consumers still build against the latest secretant). Row 4 (webservant row 7) answered by [FINDING]; its fix landed as `StoreError::Changed`. Re-check the lane-state pin each PR window only if with-secret/user-request lag again.

## Rules that bite
Never print a secret value in tests/logs. Crates.io deps only. Sonnet only. Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per project per day. Write Windows files with the Write tool. Gates before [READY]: fmt, clippy default and --all-features, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` (also --all-features), deny, tests. One changelog fragment per PR. Ack every synapse message; message values have no spaces. No public text naming an unfixed flaw. Build via `python C:/Projects/tools/build-slot.py -- cargo ...`.
