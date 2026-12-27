# SecretAnt lane HANDOFF

Rewritten 2026-12-24 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main b4666cd = 0.3.12 (#81, merged 2026-12-26T01:12Z; its branch and worktree are gone). Newest publish: 0.3.9.
- On the d47 rebase drop 93daf90 and 115849f and their fragment sentences (both are in main through #82).
- PR #83 (d46, lane/secretant-d46-pr, head 9ef7d29, worktree C:/Projects/secretant-wt-d46r): CI 14/14, [READY] sent 2026-12-26. After merge: delete its remote branch, the worktree, lane/secretant-d46 and lane/secretant-d46-on-81.
- lane/secretant-d47 (pushed, two fixes at 65164d1, then the repin, stacked on d46's ef8d02d): two hint fixes (pm-ants task), tests seen red then green; fragment changelog.d/no-terminal-and-denied-hints.md. PR in a later window after d46's. Gate passed at 65164d1 with and without `hello`. Its touched lines still need a mutation run. Also carries the redactant 0.1.25 repin (pm-ants task), gated the same way.
- d47 also has auditant 0.7.1 and rpassword 8.0.0 bumps: fmt and clippy (all features) passed at 0219dee (2026-12-25); tests NOT run (PM build trim). Run them in d47's PR window, after the rebase. Then [STATUS] dep rows to pm-ants (7 rows: redactant x2 = #82; rmcp, tokio x2 = d46; auditant, rpassword = d47).
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): describe only new behaviour, except the one sentence the PM ordered in #81's fragment.

## WAIT
WAIT: #83 merged | check: gh pr view 83 --repo ThinkersJournal/secretant --json state | wake: 2026-12-27T01:33:00Z
Held by pm-assist to 12-27T00:05Z (second PR of the day). Then: clean up as above, `git rebase --onto origin/main 9ef7d29 lane/secretant-d48-on-83`, open its PR if its gate passed.

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
0. **One PR in the 12-28 window (pm-ants):** lane/secretant-d52 (afa42bd, worktree C:/Projects/secretant-wt-claims) = d51 + ROADMAP rows 15-19, rows 15/16/19 built, the wire.rs no-timeout fix, and the README/ROADMAP text for the live Cloudflare run. One fragment. After #83 merges: `git rebase --onto origin/main 9ef7d29` to a new branch name (no force), open the PR. PR must say: README side moved for `--passphrase-env` (exit 2 with a name, 0 without); egress.allow is restrict-only, not DESIGN's deny-by-default; vendored openssl-src 400 (linux-secret-service job passed on d51). Gate at 3fece81 2026-12-26 green; 46b30d5/afa42bd changed one test and docs (wire red/green, README tests rc=0): gate the rebased head in full. After merge delete d47, d48, d48-on-83, d49, d49-on-83, d50, d51, d52 and temp worktrees wt-d52, wt-d53, wt-claims, wt-followup.
0a. Rows 15/16/19 mutation run (scratchpad mut-rows.sh, log mut-rows.log, 19 mutants): record in docs/MUTATION-RECORD.md; add docs/CLAIMS.md rows for their README sentences.
0b. Then ROADMAP rows 17, 18 (18 destroys data: off by default, never on read), and the UNTESTED rows of docs/CLAIMS.md (pm-ants task).
0c. Cloudflare live run is done (private record C:/Projects/.lane-state/secretant-cf-live/RECORD.md); token revoke and Worker delete are CireSnave's board item. Nothing to do.
1. #81's mutation record is done, on d46: 25 mutants, 20 caught, 2 missed, 3 unviable. d47 is stacked on the old d46 commit ef8d02d: `git rebase --onto <d46 as merged> ef8d02d`.
2a. d48 is now lane/secretant-d48-on-83 (f173de0, on #83's head, worktree C:/Projects/secretant-wt-followup): fixes for the 3 Low in #81's review, secretant-mcp README claim tests, ROADMAP status line. Gate 2026-12-26 at f173de0: fmt, clippy, full suite with hello rc=0; mutation run 8 = 6 caught, 2 unviable, recorded at a186243 (docs only since). Delete old lane/secretant-d48 after its PR merges.
2c. d49 is now lane/secretant-d49-on-83 (e4e4a9a, on d48-on-83, worktree C:/Projects/secretant-wt-claims): docs/CLAIMS.md, claim tests, reader-round README fixes, trial record, one fragment. Gate 2026-12-26 at 28ece23 (fmt, clippy, full suite with hello) rc=0; docs only since. PR after d48 merges; delete old lane/secretant-d49 then.
2. Claim tests for secretant-mcp `placed`/`in-sync` owner-only and the approval prompt itself still need a `hello` build and a person.
3. Issues sweep and secretant-mcp dependency read weekly (both 2026-12-24: 0 open; all newest after d46).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. No Claude-Session trailer or claude.ai session link in commits or PR bodies (PM, board 790, 2026-12-27); keep Co-Authored-By and the "Generated with" line. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
