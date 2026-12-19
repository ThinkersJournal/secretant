# SecretAnt lane HANDOFF

Rewritten 2026-12-18 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 1c00d20 (0.3.3). 0.3.0 (Breaking: `put`/`rotate` refuse an empty value) is on crates.io, docs.rs ok. Since: #71 OS-wrap mutants workflow (0 missed on ubuntu and macOS), #72 README from the 0.3.0 registry trial, #73 deliver lines end with the target. PM publishes; check crates.io before any registry trial.
- Mutation record `docs/MUTATION-RECORD.md`: Done at `--jobs 1`: deliver, maintain, store, cloudflare, secretant-mcp, the CLI, the OS key wrap code. NOT yet run (2026-12-19, pm-ants audit): read.rs, value.rs, prompt.rs, secrets_step.rs, place_step.rs, installer.rs; runs started 2026-12-19 from the lane worktree (outputs C:/Projects/mut-rest-<file>, status C:/Projects/mut-rest.status).
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool, so it is not removed (ask before removing). Remote branch lane/secretant (old, fcbd0a5) is audited safe-to-delete; the classifier denied the delete: needs the user, do not delete it yourself.
- Public-wording rule (PM): a flaw stays in a private note until its fix ships; PR text is neutral from the first push.

## WAIT
- Nothing. No open PRs or issues (read 2026-12-19). Asked pm-ants for a candidate audit (no soft-stop).

## Next, in order
1. Whatever pm-ants audits. Fresh branch lane/secretant-d37 is open in this worktree.
3. pm-ants queue: fresh-eyes rerun when the PM publishes again; `run_with_secret` slice: send pm-ants `docs/DESIGN-RUN-WITH-SECRET.md` and the exact API and wait for their read before building.
4. Issues sweep weekly (`tools/issue-disposition.sh`); upstream rows with named blockers stay as they are.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
