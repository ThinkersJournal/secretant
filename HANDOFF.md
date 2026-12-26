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
WAIT: #83 merged | check: gh pr view 83 --repo ThinkersJournal/secretant --json state | wake: 2026-12-26T06:23:00Z
Then: clean up as above, rebase d48 onto main (drop its deliver_exits_0 copy), run its remaining checks, open its PR.

## Held
- `run_with_secret`: trigger is a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. #81's mutation record is done, on d46: 25 mutants, 20 caught, 2 missed, 3 unviable. d47 is stacked on the old d46 commit ef8d02d: `git rebase --onto <d46 as merged> ef8d02d`.
2a. lane/secretant-d48 (765ddf2, pushed, off bf1542a, worktree C:/Projects/secretant-wt-followup): fixes for the 3 Low in #81's review, secretant-mcp README claim tests, ROADMAP status line. 2026-12-25: control green (secretant lib/bins/cli/readme_claims, mcp status_words), five hand breaks each red by name, plan_blocked red at fa39ecf; `&&`->`||` at state_of is caught by deliver_exits_0. Still to run: clippy, the other test targets, `hello`. PR after #81 merges.
2c. lane/secretant-d49 (336cd67, pushed, off 9571ccc, worktree C:/Projects/secretant-wt-claims): docs/CLAIMS.md and nine claim tests, all verified with known-bads; final gate 2026-12-25 fmt, clippy, full suite rc=0 at 336cd67. PR after d46/d48; take main's deliver-blocked-lines.md fragment fix.
2. Claim tests for secretant-mcp `placed`/`in-sync` owner-only and the approval prompt itself still need a `hello` build and a person.
3. Issues sweep and secretant-mcp dependency read weekly (both 2026-12-24: 0 open; all newest after d46).

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
