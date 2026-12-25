# SecretAnt lane HANDOFF

Rewritten 2026-12-24 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 73c0f49 = 0.3.11 (#82, merged 2026-12-25T05:48Z; its branch and worktree are gone). Newest publish: 0.3.9.
- PR #81 (lane/secretant-d45, head 9571ccc; temporary worktree C:/Projects/secretant-wt-d45): CI 11/11, [READY] sent 2026-12-25 07:03Z. Merges 2026-12-26T00:05Z as 0.3.12 at the earliest; then delete the remote branch and the worktree, and do d46.
- On the d47 rebase drop 93daf90 and 115849f and their fragment sentences (both are in main through #82).
- lane/secretant-d46 (pushed, stacked on 81da645): README claim tests (all seen red), README fixes, trial record, fragment changelog.d/readme-claims-tests.md. After #81 merges: delete its remote branch, `git rebase --onto origin/main 81da645`, gate (fmt, clippy, test), PR. Trial rebase onto d45 (2026-12-25): one conflict, crates/secretant-mcp/Cargo.toml at 27761df; keep tokio 1.55.0, auditant 0.7.1, redactant 0.1.25; then `cargo metadata --locked` and check-fragment pass.
- lane/secretant-d47 (pushed, two fixes at 65164d1, then the repin, stacked on d46's ef8d02d): two hint fixes (pm-ants task), tests seen red then green; fragment changelog.d/no-terminal-and-denied-hints.md. PR in a later window after d46's. Gate passed at 65164d1 with and without `hello`. Its touched lines still need a mutation run. Also carries the redactant 0.1.25 repin (pm-ants task), gated the same way.
- d47 also has auditant 0.7.1 and rpassword 8.0.0 bumps: fmt and clippy (all features) passed at 0219dee (2026-12-25); tests NOT run (PM build trim). Run them in d47's PR window, after the rebase. Then [STATUS] dep rows to pm-ants (7 rows: redactant x2 = #82; rmcp, tokio x2 = d46; auditant, rpassword = d47).
- Mutation run on #81's Rust diff (25 listed): worktree C:/Projects/secretant-wt-mutants at 81da645 (same .rs as bf1542a). First run invalid (docs/MUTATION-RECORD.md). Rerun per package: timed baseline, then `--in-diff` with limit 5x baseline, own target dir, opt-level 2; secretant `--lib --bins --test cli --test readme_claims`, secretant-mcp `--lib --test status_words`. A restart kills it. Check any miss against the full suite; record test set, baseline, limit, counts; remove that worktree.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): describe only new behaviour, except the one sentence the PM ordered in #81's fragment.

## WAIT
WAIT: #81 merged | check: gh pr view 81 --repo ThinkersJournal/secretant --json state | wake: 2026-12-26T00:20:00Z
Then: delete remote lane/secretant-d45 (verify absent with a control), remove C:/Projects/secretant-wt-d45, `git rebase --onto origin/main 81da645` for d46.

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. Mutation record for #81's diff: `secretant` done at 81da645 (18: 13 caught, 2 missed, 3 unviable, baseline 137 s, limit 685 s, opt-level 2; output in the session scratchpad mut-secretant/). Misses, by reading, in deliver.rs:349 state_of: `<`->`<=` equivalent (v == latest with equal bytes returns earlier); `&&`->`||` real gap (hand edit of a file placed from an older version must say drifted), which survived #81's run; d48's deliver_exits_0 test is red under that break (hand run at 765ddf2). `secretant-mcp` half waiting for a slot (baseline 3 s, limit 300 s). Then record in docs/MUTATION-RECORD.md, STATUS to pm-ants, remove C:/Projects/secretant-wt-mutants.
2a. lane/secretant-d48 (765ddf2, pushed, off bf1542a, worktree C:/Projects/secretant-wt-followup): fixes for the 3 Low in #81's review, secretant-mcp README claim tests, ROADMAP status line. 2026-12-25: control green (secretant lib/bins/cli/readme_claims, mcp status_words), five hand breaks each red by name, plan_blocked red at fa39ecf; `&&`->`||` at state_of is caught by deliver_exits_0. Still to run: clippy, the other test targets, `hello`. PR after #81 merges.
2c. lane/secretant-d49 (4ca621b, pushed, off 9571ccc, worktree C:/Projects/secretant-wt-claims): docs/CLAIMS.md and six new claim tests (two files named readme_more_claims.rs). Ticket queued 2026-12-25 ~17:05Z: control, then seven known-bads (scratchpad d49-breaks.sh, d49-break.py). Report results by name to pm-ants. Left UNTESTED: algorithms, timed-out/approval-unavailable words, server exit on an unopenable store.
2. Claim tests for secretant-mcp `placed`/`in-sync` owner-only and the approval prompt itself still need a `hello` build and a person.
3. Issues sweep and secretant-mcp dependency read weekly (both 2026-12-24: 0 open; all newest after d46).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
