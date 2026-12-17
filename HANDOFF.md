# SecretAnt lane HANDOFF

Rewritten 2026-12-06 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants.
- main fc7665ff (0.2.11). PR #52 open on lane/secretant-d13 (dependency refresh; lane-state held 0.36 by with-secret 0.18, named in ROADMAP). Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- 2026-12-06 tasks from pm-ants both ANSWERED by [FINDING]: #14 (empty passphrase) already fixed on main since #19, test tests/cli.rs an_empty_passphrase_is_refused_by_init_and_by_every_unlock passes; crates.io 0.0.2 is a placeholder (no CLI, no FileStore). Nothing owed.
- Known unverified: "wiped on drop" has no test; Unix owner-only test not run by the lane; Hello approver fake-tested only. easyants-card.toml pins `cargo add secretant@0.2.1`.
- Remote lane/secretant (old, fcbd0a5) is audited safe-to-delete; delete was denied by the classifier: needs the user. Do not delete it yourself.
- TODO: read the advisory `portfolio` job at the pin; disposition any new Medium.

## WAIT
PR #52 gate (pm-assist). After it merges: start AuditAnt row 3 as option A (secretant-mcp record to auditant 0.3.1, behind a feature) unless pm-ants answers B to my [ASK].

## Next rows (pm-ants [TASK] audit-rows 2026-12-16, one PR per window)
2 dependency refresh (windows-sys 0.101, configurant newer, rmcp; semver-checks); 3 AuditAnt adoption (auditant 0.3.1); 4 webservant ROADMAP row 7: say what API it needs; 5 fresh-eyes trial + mutation run; 6 Unix perms + README tests; 7 ROADMAP+HANDOFF refresh; 8 configurant/webhostant re-verification. Ask pm-ants: CHANGELOG.md line 137 still names patent numbers (history, left alone).
## Rules that bite
Never print a secret value in tests/logs. Crates.io deps only. Sonnet only. Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per project per day. Write Windows files with the Write tool. Gates before [READY]: fmt, clippy default and --all-features, `RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps` (also --all-features), deny, tests. One changelog fragment per PR. Ack every synapse message; message values have no spaces. No public text naming an unfixed flaw.
