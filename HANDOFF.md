# SecretAnt lane HANDOFF

Rewritten 2026-12-06 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants.
- main 87a3377. PR #47 open (hub card example whole file, serde_json 1.0.157, coderipper 0.52.2 pin, tests/card_example.rs) on lane/secretant-d9. Worktree secretant-wt-lane holds untracked .releaseant/ and supertool, so it is not removed (ask before removing).
- 2026-12-06 tasks from pm-ants both ANSWERED by [FINDING]: #14 (empty passphrase) already fixed on main since #19, test tests/cli.rs an_empty_passphrase_is_refused_by_init_and_by_every_unlock passes; crates.io 0.0.2 is a placeholder (no CLI, no FileStore). Nothing owed.
- Known unverified: "wiped on drop" has no test; Unix owner-only test not run by the lane; Hello approver fake-tested only. easyants-card.toml pins `cargo add secretant@0.2.1`.
- Remote lane/secretant (old, fcbd0a5) is audited safe-to-delete; delete was denied by the classifier: needs the user. Do not delete it yourself.
- TODO: read the advisory `portfolio` job at the pin; disposition any new Medium.

## WAIT
PR #47 gate (pm-assist); read CI there. pm-ants audits my queue; I asked which rows remain.

## Next rows
No unblocked ROADMAP row. Candidates: a "wiped on drop" test; run_with_secret design note (to pm-ants first, not code).

## Rules that bite
Never print a secret value in tests/logs. Crates.io deps only. Sonnet only. Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per project per day. Write Windows files with the Write tool. Gates before [READY]: fmt, clippy default and --all-features, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` (also --all-features), deny, tests. One changelog fragment per PR. Ack every synapse message; message values have no spaces. No public text naming an unfixed flaw.
