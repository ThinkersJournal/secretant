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
0. **Two PRs (pm-ants split rule: over ~100k hand-written chars; d58 was 138,769).** Part 1, 12-28 window: lane/secretant-d59 = f5bb2bb (96,911 hand-written, rows 15/16/19; pushed; worktree C:/Projects/secretant-wt-d53). Whole gate at f5bb2bb: every rc=0, start and end f5bb2bb, clean tree; read 2026-12-27T09:40Z (scratchpad d59-gate.sh, d59-gate.log). Part 1 PR says: README side moved for `--passphrase-env` (exit 2 with a name, 0 without); egress.allow is restrict-only, not DESIGN's deny-by-default; vendored openssl-src 400 (linux-secret-service passed on d51); total and hand-written chars; its mutation record entry comes in part 2.
    Part 2, 12-29 window (needs part 1's code): lane/secretant-d60 = 1fc3a74 (d58 + its own fragment delivery-targets-and-retire.md; shared fragment back to part 1's text; 58,389 chars vs f5bb2bb; pushed; worktree secretant-wt-d52). d58 stays as the pre-split record. After part 1 squash-merges: merge origin/main into d60 (plain push), check-fragment, gate whole at the final head with SHA start and end, READY with total and hand-written chars.
    HANDOFF.md is committed on lane/secretant-d47 (this worktree): its code is on d58, but move HANDOFF to a fresh lane branch before deleting d47. After part 2 merges delete d47, d48, d48-on-83, d49, d49-on-83, d50 to d60 and temp worktrees wt-d52, wt-d53, wt-claims, wt-followup, wt-d56, wt-d57.
0b. Mutation: every source file has an entry in docs/MUTATION-RECORD.md except src/lib.rs, which lists 0 mutants (control: deliver.rs 109), 2026-12-27; nothing to run. Registry trial waits for a published version with these settings (newest 0.3.9).
0a. Mutation for rows 15-19 is done and recorded in docs/MUTATION-RECORD.md (on d58).
0c. Cloudflare live run is done (private record C:/Projects/.lane-state/secretant-cf-live/RECORD.md); token revoke and Worker delete are CireSnave's board item. Nothing to do.
2. Claim tests for secretant-mcp `placed`/`in-sync` owner-only and the approval prompt itself still need a `hello` build and a person.
3. Issues sweep and secretant-mcp dependency read weekly (both 2026-12-24: 0 open; all newest after d46).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. No Claude-Session trailer or claude.ai session link in commits or PR bodies (PM, board 790, 2026-12-27); keep Co-Authored-By and the "Generated with" line. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
