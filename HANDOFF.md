# SecretAnt lane HANDOFF

Rewritten 2026-12-23 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main a8f12e8 = 0.3.9, on crates.io, tagged v0.3.9, docs.rs built. Registry trial done 2026-12-23 (docs/FRESH-EYES-TRIAL.md).
- PR #80 (lane/secretant-d44, head 282ea05): green; [READY] resent 2026-12-24T00:06Z, waiting on the gate (stamps 0.3.10).
- lane/secretant-d45 (stacked on d44): claim tests (1f76754), deliver plan/line fix (d91668d), then State::VersionGone (pm-ants row; commit once red-then-green is seen). Open its PR after #80 merges (rebase --onto origin/main 282ea05).
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): no account of what a published version did wrongly; describe only new behaviour.

## WAIT
WAIT: #80 merged | check: gh pr view 80 --repo ThinkersJournal/secretant --json state | wake: 2026-12-24T03:00:00Z

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. After #80 merges: delete its remote branch, rebase d45 onto origin/main, open its PR.
2. Not yet run: secretant-mcp `placed`/`in-sync`/`store-error`/"Delivering twice" (needs a `hello` build and a person's approval); the `denied` hint does not say a build lacks `hello` (code change, ask pm-ants).
3. Possible code change, ask pm-ants: with no terminal, `export`/`import` missing `--bundle-passphrase-stdin` names the store's unlock flags instead.
4. Library task of the README from the registry (not yet run). 5. Issues sweep weekly (0 open on 2026-12-23). 6. Whatever pm-ants audits next.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
