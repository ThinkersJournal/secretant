# SecretAnt lane HANDOFF

Rewritten 2026-12-19 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main c3c64dd (0.3.5; #75 configurant 0.15.0 merged 2026-12-19; 0.3.4 not yet published at last read). crates.io max was 0.3.0 at last read; PM publishes daily, 0.3.3 may never appear. Mutation record complete for every file (docs/MUTATION-RECORD.md), CLI Cloudflare tests run through the test-only feature `test-base-url` (loopback-only guard, off by default).
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing). Branch lane/secretant-d39 is open here, no changes. No other worktrees, no open PRs.
- Public-wording rule (PM): no account of what a published version did wrongly; describe only new behaviour.

## WAIT
- PM publish of 0.3.4 (due from about 03:00Z 2026-12-20; pm-ants mails when reported). Then: read crates.io max_version, tag v0.3.4 on its commit if missing, docs.rs `https://docs.rs/crate/secretant/<ver>/status.json`, then a registry README trial by a fresh Sonnet agent (README only) and record it in docs/FRESH-EYES-TRIAL.md.
- `run_with_secret`: HELD. Trigger: a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings (pm-ants, pending CireSnave's objection) are in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. The README trial after the publish. 2. Issues sweep weekly (`tools/issue-disposition.sh`). 3. Whatever pm-ants audits next.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
