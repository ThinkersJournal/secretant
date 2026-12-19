# SecretAnt lane HANDOFF

Rewritten 2026-12-18 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main c1c97c4 (0.2.28). crates.io has 0.2.18 (the PM publishes; tag v0.2.18). Landed 2026-12-17/18: #63 to #66 (mutation tests for deliver, maintain, store, cloudflare), #67 (atomic replace on save; CI now tests secretant-mcp; every earlier mutation run repeated at `--jobs 1`), #68 (refusals carry a fixed hint; status words in crates/secretant-mcp/README.md; mcp survivors tested; hello tests and the no-hello binary in CI).
- Mutation record `docs/MUTATION-RECORD.md`: deliver, maintain, store (Windows and Linux), cloudflare, secretant-mcp done at `--jobs 1`. The CLI (`src/main.rs`) is done in this PR (d33): 31 of 88 missed, all tested or moved into tested functions.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool, so it is not removed (ask before removing). Remote branch lane/secretant (old, fcbd0a5) is audited safe-to-delete; the classifier denied the delete: needs the user, do not delete it yourself.
- Public-wording rule (PM): a flaw stays in a private note until its fix ships; PR text is neutral from the first push.

## WAIT
- After the 00:23Z 12-19 publish of secretant 0.2.28 (or whatever the gate sends): read https://docs.rs/crate/secretant/latest/status.json; if doc_status is false add the neutral README line "API docs are not on docs.rs yet for this version; see the repository" until it passes (PM rule). Then the registry README trial (fresh-eyes rerun with a registry dependency).
- Local nightly-2026-12-18 doc: root crate fine (--all-features, rc=0); secretant-mcp with `audit` fails on opendal-core 0.60.0 (E0477), publish=false so no docs.rs build. Reported to pm-ants.

## Next, in order
1. d33 PR (CLI mutation tests, auditant 0.4.8, clippy for secretant-mcp in CI): merge it, then remove worktree and branch.
2. Row 9 remainder: measure the keystore and systemd-creds mutants where the key store answers (os-store-probe.yml runs those tests with SECRETANT_OS_WRAP_REQUIRED=1); on a plain Linux box those tests skip, so the mutants are not measured there.
3. pm-ants queue: fresh-eyes rerun when the PM publishes again; `run_with_secret` slice: send pm-ants `docs/DESIGN-RUN-WITH-SECRET.md` and the exact API and wait for their read before building.
4. Issues sweep weekly (`tools/issue-disposition.sh`); upstream rows with named blockers stay as they are.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
