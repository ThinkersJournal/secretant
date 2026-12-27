# SecretAnt lane HANDOFF

Rewritten 2026-12-24 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 865432e = 0.3.13 (#83, merged 2026-12-27T02:12:20Z; its branches and worktree are gone). Newest publish: 0.3.9.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): describe only new behaviour, except the one sentence the PM ordered in #81's fragment.

## WAIT
WAIT: 12-28 PR window | check: date -u (at or after 2026-12-28T00:05Z) | wake: 2026-12-28T00:09:00Z
Then open the one PR from lane/secretant-d55 (item 0).

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
0. **One PR in the 12-28 window (pm-ants):** lane/secretant-d55 (c41fa21, pushed; worktree C:/Projects/secretant-wt-d52) = d52 rebased on main 865432e: d51 + rows 15-19 (17, 18 restrict-only) + wire.rs fix + live Cloudflare run text. Full gate on c41fa21 green (2026-12-27: fmt, clippy, tests, test-base-url, mcp without hello, deny). PR must say: README side moved for `--passphrase-env` (exit 2 with a name, 0 without); egress.allow is restrict-only, not DESIGN's deny-by-default; vendored openssl-src 400 (linux-secret-service passed on d51). After merge delete d47, d48, d48-on-83, d49, d49-on-83, d50, d51, d52, d53, d54, d55 and temp worktrees wt-d52, wt-d53, wt-claims, wt-followup.
0a. Mutation for rows 15-19 is done and recorded on d56. Two more branches off d55's c41fa21, pushed, not yet in d55 and not gated whole: lane/secretant-d56 (3792de3; worktree wt-d56; README sentence tests, CLAIMS rows, mutation record) and lane/secretant-d57 (570cdc2; wt-d57; README answers from a reader round, trial record). Plan: merge both into d55 before the 12-28 PR and gate the result whole, unless pm-ants says otherwise. After the PR merges delete d56, d57 and both worktrees too.
0c. Cloudflare live run is done (private record C:/Projects/.lane-state/secretant-cf-live/RECORD.md); token revoke and Worker delete are CireSnave's board item. Nothing to do.
1. #81's mutation record is done, on d46: 25 mutants, 20 caught, 2 missed, 3 unviable. d47 is stacked on the old d46 commit ef8d02d: `git rebase --onto <d46 as merged> ef8d02d`.
2a. d48 is now lane/secretant-d48-on-83 (f173de0, on #83's head, worktree C:/Projects/secretant-wt-followup): fixes for the 3 Low in #81's review, secretant-mcp README claim tests, ROADMAP status line. Gate 2026-12-26 at f173de0: fmt, clippy, full suite with hello rc=0; mutation run 8 = 6 caught, 2 unviable, recorded at a186243 (docs only since). Delete old lane/secretant-d48 after its PR merges.
2c. d49 is now lane/secretant-d49-on-83 (e4e4a9a, on d48-on-83, worktree C:/Projects/secretant-wt-claims): docs/CLAIMS.md, claim tests, reader-round README fixes, trial record, one fragment. Gate 2026-12-26 at 28ece23 (fmt, clippy, full suite with hello) rc=0; docs only since. PR after d48 merges; delete old lane/secretant-d49 then.
2. Claim tests for secretant-mcp `placed`/`in-sync` owner-only and the approval prompt itself still need a `hello` build and a person.
3. Issues sweep and secretant-mcp dependency read weekly (both 2026-12-24: 0 open; all newest after d46).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. No Claude-Session trailer or claude.ai session link in commits or PR bodies (PM, board 790, 2026-12-27); keep Co-Authored-By and the "Generated with" line. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
