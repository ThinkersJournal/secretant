# SecretAnt lane HANDOFF

Rewritten 2026-12-24 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 9f0863a = 0.3.10 (#80). Newest publish: 0.3.9.
- PR #81 (lane/secretant-d45, head bf1542a, 11/11 checks SUCCESS): HELD by pm-assist to 2026-12-25T00:05Z (0.3.11 if green). pm-assist told of the head.
- lane/secretant-d46 (pushed, stacked on 81da645): README claim tests (all seen red), README fixes, trial record, fragment changelog.d/readme-claims-tests.md. After #81 merges: delete its remote branch, `git rebase --onto origin/main 81da645`, gate (fmt, clippy, test), PR.
- Mutation run on #81's Rust diff (25 listed): worktree C:/Projects/secretant-wt-mutants at 81da645 (same .rs as bf1542a). A restart kills it; rerun `cargo mutants --workspace --in-diff <git diff 9f0863a 81da645 -- '*.rs'> --no-shuffle --jobs 1 --timeout 600 -- --locked` via build-slot, then record in docs/MUTATION-RECORD.md and remove that worktree.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): describe only new behaviour, except the one sentence the PM ordered in #81's fragment.

## WAIT
WAIT: #81 merged | check: gh pr view 81 --repo ThinkersJournal/secretant --json state | wake: 2026-12-25T00:20:00Z

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- redactant repin in secretant-mcp (PM ruling 746): only after pm-ants says the fixed version is on crates.io; one small PR, neutral dependency-bump line.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. Finish the mutation record (above), STATUS counts to pm-ants.
2. Not yet run: secretant-mcp `placed`/`in-sync`/`store-error`/"Delivering twice" (needs a `hello` build and a person's approval); the `denied` hint does not say a build lacks `hello` (code change, ask pm-ants).
3. Ask pm-ants: with no terminal, `export`/`import` missing `--bundle-passphrase-stdin` names the store's unlock flags instead. Issues sweep weekly (0 open on 2026-12-23).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
