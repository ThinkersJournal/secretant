# SecretAnt lane HANDOFF

Rewritten 2026-12-18 by the lane. Current state only; history is in git.

## State
- Repo ThinkersJournal/secretant. Cluster PM pm-ants; [READY] to pm-assist cc pm-ants. Gate allocates versions: push none.
- main 2f9ea8f (0.2.27). crates.io has 0.2.18 (the PM publishes; tag v0.2.18). Landed 2026-12-17/18: #63 to #66 (mutation tests for deliver, maintain, store, cloudflare), #67 (a save replaces the store file in one rename so a reader never finds it absent; CI now tests secretant-mcp; every earlier mutation run repeated at `--jobs 1`), #68 (refusals carry a fixed hint; status words in crates/secretant-mcp/README.md; mcp survivors tested; hello tests and the no-hello binary in CI).
- Mutation record `docs/MUTATION-RECORD.md`: deliver, maintain, store (Windows and Linux), cloudflare, secretant-mcp done at `--jobs 1`. Only the CLI (`src/main.rs`) is left.
- Worktree secretant-wt-lane holds untracked .releaseant/ and supertool, so it is not removed (ask before removing). Remote branch lane/secretant (old, fcbd0a5) is audited safe-to-delete; the classifier denied the delete: needs the user, do not delete it yourself.
- Public-wording rule (PM): a flaw stays in a private note until its fix ships; PR text is neutral from the first push.

## WAIT
- PM quiet window 2026-12-18 12:30Z to 15:30Z (PM FIX tpyc34-12xo-g1): start no cargo or rustc until 15:30Z. I stopped my CLI mutation run at 65 of 88 mutants; nothing from it was recorded.

## Next, in order
1. After 15:30Z: CLI mutation run, tree clean at origin/main: `python C:/Projects/tools/build-slot.py -- cargo mutants -p secretant --features cloudflare --no-shuffle --jobs 1 --timeout 600 --file src/main.rs --output C:/Projects/mut-j1-cli -- --locked --bin secretant --test cli --test place_cloudflare` (88 mutants, about 2 h). Table and survivors into `docs/MUTATION-RECORD.md` (move "Not yet run" out), tests for what is testable, a code-path reason for the rest. Never use `--jobs 2` or a shared `CARGO_TARGET_DIR` across jobs: it gave a wrong result on Linux.
2. Row 9 remainder: measure the keystore and systemd-creds mutants where the key store answers (os-store-probe.yml runs those tests with SECRETANT_OS_WRAP_REQUIRED=1); on a plain Linux box those tests skip, so the mutants are not measured there.
3. pm-ants queue: fresh-eyes rerun when the PM publishes again; `run_with_secret` slice: send pm-ants `docs/DESIGN-RUN-WITH-SECRET.md` and the exact API and wait for their read before building.
4. Issues sweep weekly (`tools/issue-disposition.sh`); upstream rows with named blockers stay as they are.

## Rules that bite
Never print a secret value in tests, logs or errors. Crates.io deps only. Sonnet only (subagents `model: sonnet`). Never `gh auth switch`. Sign PR text `— lane: secretant`. One PR per window; one fragment `changelog.d/<topic>.md`. Cargo through `python C:/Projects/tools/build-slot.py -- cargo ...`; the slots can queue for an hour or more. A clean tracked tree before each cargo-mutants start (`git status --porcelain`). After a squash merge: `git rebase --onto origin/main <old tip>`, drop the worktree and local branch once the remote branch is gone. Ack every synapse message by id and act once.
