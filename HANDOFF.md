# SecretAnt lane HANDOFF

Rewritten 2026-12-23 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 9f0863a = 0.3.10 (#80). Last publish seen: 0.3.9 (tagged v0.3.9, registry trial in docs/FRESH-EYES-TRIAL.md).
- PR #81 (lane/secretant-d45, head 81da645): green, [READY] sent, HELD by pm-assist to 2026-12-25T00:05Z (armed there as 0.3.11 if green). Do NOT push to d45 and do not ask again.
- Work on lane/secretant-d46 (local, stacked on d45; unpushed). After #81 merges: delete its remote branch, `git rebase --onto origin/main 81da645`.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): no account of what a published version did wrongly; describe only new behaviour.

## WAIT
WAIT: #81 merged | check: gh pr view 81 --repo ThinkersJournal/secretant --json state | wake: 2026-12-25T00:20:00Z

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order (1-3 are pm-ants rows of 2026-12-24: no reply wait, report by STATUS)
1. List the README sentences with NO test yet (count + names); tests/readme_claims.rs holds 11.
2. Mutation record (docs/MUTATION-RECORD.md) for the code new in #81 (version-gone, deliver blocked lines) at 81da645: `cargo mutants --list` N>0, baseline first, each miss a test or a reason line.
3. Registry trial of the newest published secretant: read crates.io max (control: serde), install it, print --version, fresh Sonnet reader of its README.
4. Not yet run: secretant-mcp `placed`/`in-sync`/`store-error`/"Delivering twice" (needs a `hello` build and a person's approval); the `denied` hint does not say a build lacks `hello` (code change, ask pm-ants).
5. Ask pm-ants: with no terminal, `export`/`import` missing `--bundle-passphrase-stdin` names the store's unlock flags instead. Library task of the README from the registry. Issues sweep weekly (0 open on 2026-12-23).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
