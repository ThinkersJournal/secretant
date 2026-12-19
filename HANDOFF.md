# SecretAnt lane HANDOFF

Rewritten 2026-12-18 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 79bee2c (0.3.0, Breaking: `put`/`rotate` refuse an empty value). Landed 2026-12-18/19: #63 to #70 (mutation tests for every file incl. the CLI, atomic replace on save, CI tests and lints secretant-mcp, auditant 0.4.8, SERVICE-GUIDE, registry trials). PM publishes 0.3.0 after #70; crates.io was 0.2.28 (tag v0.2.28).
- Mutation record `docs/MUTATION-RECORD.md`: deliver, maintain, store (Windows and Linux), cloudflare, secretant-mcp done at `--jobs 1`. All files done at `--jobs 1`, the CLI included (31 of 88 missed, all handled; run 5 and a hand mutation cover the empty-value guard).
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool, so it is not removed (ask before removing). Remote branch lane/secretant (old, fcbd0a5) is audited safe-to-delete; the classifier denied the delete: needs the user, do not delete it yourself.
- Public-wording rule (PM): a flaw stays in a private note until its fix ships; PR text is neutral from the first push.

## WAIT
- After the 0.3.0 publish: read crates.io max_version, tag v0.3.0 on origin, then https://docs.rs/crate/secretant/latest/status.json (if doc_status is false: neutral README line "API docs are not on docs.rs yet for this version; see the repository" until it passes). Tell pm-ants/webservant nothing; pm-ants routes.
- secretant-mcp with `audit` fails `cargo doc` on nightly-2026-12-18 (opendal-core E0477); publish=false, nothing to do.

## Next, in order
1. Row 9 remainder (below). Fresh branch lane/secretant-d34 is open in this worktree.
2. Row 9 remainder: measure the keystore and systemd-creds mutants where the key store answers (os-store-probe.yml runs those tests with SECRETANT_OS_WRAP_REQUIRED=1); on a plain Linux box those tests skip, so the mutants are not measured there.
3. pm-ants queue: fresh-eyes rerun when the PM publishes again; `run_with_secret` slice: send pm-ants `docs/DESIGN-RUN-WITH-SECRET.md` and the exact API and wait for their read before building.
4. Issues sweep weekly (`tools/issue-disposition.sh`); upstream rows with named blockers stay as they are.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
