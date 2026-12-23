# SecretAnt lane HANDOFF

Rewritten 2026-12-21 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 038be4c (0.3.8). crates.io max 0.3.5 at 2026-12-23. Publish of 0.3.7/0.3.8 is HELD (pm-ants told the PM) until hotfix #79 is merged.
- PR #79 (branch lane/secretant-delete-hotfix, head 3704e66): all checks pass, 0 threads, [READY] sent 2026-12-23.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool (ask before removing).
- Public-wording rule (PM): no account of what a published version did wrongly; describe only new behaviour.

## WAIT
WAIT: PR #79 merged | check: python -c "import subprocess,sys;sys.exit('MERGED' not in subprocess.check_output(['gh','pr','view','79','--repo','ThinkersJournal/secretant','--json','state'],text=True))" | wake: 2026-12-23T19:30:00Z
WAIT: secretant above 0.3.5 on crates.io | check: python -c "import urllib.request as u,sys;sys.exit(b'\"max_version\":\"0.3.5\"' in u.urlopen(u.Request('https://crates.io/api/v1/crates/secretant',headers={'User-Agent':'generic-client'})).read())" | wake: 2026-12-24T18:00:00Z
- Merge of #79 by the gate. Check `gh pr view 79 --json state`; then delete the remote branch, start a fresh branch from origin/main, tell pm-ants (task stop=merged and PM told).
- Publish after that. Then: read crates.io max_version, tag it on its commit if missing, docs.rs `https://docs.rs/crate/secretant/<ver>/status.json`, run the delete CLI trial on the registry build (including delete, put, doctor, restore-test).
- `run_with_secret`: HELD. Trigger: a user-request release with SecretRun (OneUse) on crates.io; owner consent lane. Rulings in docs/DESIGN-RUN-WITH-SECRET.md. No MCP tool until then.
- ROADMAP row 8 remainder waits on the Humboldt installer owner.

## Next, in order
1. After #79: README fixes from the third reader (a single `export` also leaves `BUNDLE.prev`; say what `import --conflict replace` does to version numbers; what `doctor` needs and prints; `export` without the bundle passphrase flag gives a misleading "no terminal" message), recorded in docs/FRESH-EYES-TRIAL.md.
2. Not yet run: secretant-mcp `placed`/`in-sync`/`store-error`/"Delivering twice" (needs a `hello` build and a person's approval); the `denied` hint does not say a build lacks `hello` (a code change, ask pm-ants).
3. Registry README trial of the library task after the publish. 4. Issues sweep weekly (0 open on 2026-12-23). 5. Whatever pm-ants audits next.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
