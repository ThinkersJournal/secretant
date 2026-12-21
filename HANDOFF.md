# SecretAnt lane HANDOFF

Rewritten 2026-12-21 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 4d50c24 (0.3.7, #77: Store::delete, `secretant delete`, `list --deleted`; format 2 only while a deleted name is recorded; ledger/Cloudflare manifest/host.json damaged-file tests; auditant 0.5.0; secretant-mcp README run and fixed). crates.io max 0.3.5 at last read; PM publishes daily, 0.3.6 or 0.3.7 may never appear alone.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing). Branch lane/secretant-d41 from main, no changes. No open PRs.
- Public-wording rule (PM): no account of what a published version did wrongly; describe only new behaviour.

## WAIT
- C4 mutation run, queued through `scratchpad/c4.sh` (store.rs: delete, next_version, deleted, drop_previous, apply_import, save, put, put_many; main.rs: api_base, loopback_http_url, has_terminal; waits on the 2-slot mutation pool). When done: record counts BY NAME in docs/MUTATION-RECORD.md (clean tracked tree before it starts). If the lane restarted, rerun the same two commands.
- PM publish of 0.3.7 (pm-ants mails when reported). Then: read crates.io max_version, tag it on its commit if missing, docs.rs `https://docs.rs/crate/secretant/<ver>/status.json`.
- `run_with_secret`: HELD. Trigger: a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. C4 counts into MUTATION-RECORD. 2. Not yet run: secretant-mcp `placed`/`in-sync`/`store-error`/"Delivering twice" (needs a `hello` build and a person's approval); the `denied` hint does not say a build lacks `hello` (a code change, ask pm-ants). 3. Registry README trial of the library task after the publish. 4. Issues sweep weekly (`tools/issue-disposition.sh`). 5. Whatever pm-ants audits next.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
