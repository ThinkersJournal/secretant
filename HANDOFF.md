# SecretAnt lane HANDOFF

Rewritten 2026-12-24 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 865432e = 0.3.13 (#83, merged 2026-12-27T02:12:20Z; its branches and worktree are gone). Newest publish: 0.3.9.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): describe only new behaviour, except the one sentence the PM ordered in #81's fragment.

## WAIT
WAIT: 12-28 PR window | check: date -u (at or after 2026-12-28T00:05Z) | wake: 2026-12-28T00:09:00Z
Then open part 1 from lane/secretant-d59 (item 0).

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
0. **Two PRs (pm-ants split rule: over ~100k hand-written chars; d58 was 138,769).** Part 1, 12-28 window: lane/secretant-d59 = f5bb2bb (96,911 hand-written, rows 15/16/19; pushed; worktree C:/Projects/secretant-wt-d53). Whole gate: scratchpad d59-gate.sh, log d59-gate.log, running when written. Part 1 PR says: README side moved for `--passphrase-env` (exit 2 with a name, 0 without); egress.allow is restrict-only, not DESIGN's deny-by-default; vendored openssl-src 400 (linux-secret-service passed on d51); total and hand-written chars; its mutation record entry comes in part 2.
    Part 2, 12-29 window: d58 (47f14bb, whole gate green there; worktree secretant-wt-d52) = rows 17/18 + d56 + d57, about 42k. After part 1 squash-merges, make a new branch, merge origin/main into it (never rewrite a pushed branch), fragment for part 2 only, gate whole at the final head.
    HANDOFF.md is committed on lane/secretant-d47 (this worktree): its code is on d58, but move HANDOFF to a fresh lane branch before deleting d47. After part 2 merges delete d47, d48, d48-on-83, d49, d49-on-83, d50 to d59 and temp worktrees wt-d52, wt-d53, wt-claims, wt-followup, wt-d56, wt-d57.
0b. While waiting (pm-ants): mutation rows beyond 17/18 (per file, own CARGO_TARGET_DIR, list count > 0 first); registry trial once a version with these settings is published.
0a. Mutation for rows 15-19 is done and recorded in docs/MUTATION-RECORD.md (on d58).
0c. Cloudflare live run is done (private record C:/Projects/.lane-state/secretant-cf-live/RECORD.md); token revoke and Worker delete are CireSnave's board item. Nothing to do.
2. Claim tests for secretant-mcp `placed`/`in-sync` owner-only and the approval prompt itself still need a `hello` build and a person.
3. Issues sweep and secretant-mcp dependency read weekly (both 2026-12-24: 0 open; all newest after d46).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. No Claude-Session trailer or claude.ai session link in commits or PR bodies (PM, board 790, 2026-12-27); keep Co-Authored-By and the "Generated with" line. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
