# Fresh-eyes trial of the README (2026-12-17)

**Method.** A fresh Sonnet agent with no earlier context was given only `README.md` (it may also read `--help` output and compiler errors). `secretant` was a path dependency on a `git archive` of `origin/main` at 7e05c3d (version 0.2.15; the crates.io release is older, so this is not yet the registry repeat). Three tasks: a library program that stores and reads back one secret; the command line (`init`, `put`, `list`, `run`, `deliver`); and one claim from the README about what the tool protects. Builds ran through the shared build slots.

**Results.**

| Task | Outcome |
|---|---|
| Library: create a store, put, read back by name | Worked first time from the "Ten lines" example (41 s build). Not stated in the README then: whether `create` needs the file absent, whether a `put` is saved at once, what `expose()` returns. |
| Command line | `init` as shown needs a terminal and failed from a script; the store path was not named; `put`, `list` and `run` worked as written. `deliver` could not be used: the README gave no manifest example and the agent's six guessed shapes were all answered "the manifest is not valid". |
| A protection claim (a value is never an argument; no value in output) | Held. A canary given as an argument or as a wrong passphrase did not appear in any output, and the store file held no plaintext. |

**Fixed in the README by the PR that records this trial:** the scriptable form of `init`; that `init` prints nothing and what `store.json.prev` is; the default store path on each platform and the `--store` / `SECRETANT_STORE` choices; that `create` needs the file absent, that every `put` is on disk before it returns, and that `expose()` gives bytes; and a worked `deliver` manifest with `plan`, `apply` and `verify`.

**Not fixed here (for the cluster PM):** the manifest error says only "the manifest is not valid", without naming the field. That is a code change (the message must not echo manifest text); and the registry repeat of this trial, after the next publish, which will also show whether the README's `cargo add secretant` form matches the published API.

## Registry repeat: secretant 0.2.18 from crates.io (2026-12-17)

**Method.** A fresh Sonnet agent, README only (read from the registry copy of 0.2.18), `cargo add secretant@0.2.18`, the command-line binary from `cargo install secretant --version 0.2.18`. Tasks: the library example; the command line including `deliver` with the README manifest; the README's advice on a refused save; one "does not do" claim.

| Task | Outcome |
|---|---|
| Library | Worked after one guess (the hidden `tempfile` setup lines); passed first time. |
| Command line | `init`, `put`, `list`, `run` worked. `deliver` worked once the manifest used native Windows paths with existing parent directories; with Git Bash `/c/...` paths `apply` failed with a message that names neither the target nor the cause. |
| Refused save | Worked after guessing: 0.2.18's README says only "open the store again and repeat the change" with no code (the retry example is added after 0.2.18). |
| A "does not do" claim | Held: a value given as an argument is refused; the store and `.prev` hold no plaintext; a wrong passphrase prints no value. No secret appeared in any output other than the delivered files. |

**Compared with the git-archive trial above:** `deliver` is now usable from the README (the first trial could not use it at all), and the manifest error names the field (0.2.18).

**Fixed in the README by the PR that records this repeat:** the bare `secretant init` line now says it needs a terminal; `store.json.prev` appears after the first change, not at `init`; both optional features (`cloudflare`, `os-keystore`) are named; why a value as an argument is refused; native paths and existing parent directories for `deliver`.

**Not fixed here (a code change, for the cluster PM):** the delivery error "a target could not be read or written" does not say which target or why, and `deliver plan` says "create" for a target whose parent directory is missing. Any new wording must name the target and the cause class, never a value.

## Registry repeat: secretant 0.2.28 from crates.io (2026-12-19)

**Method.** A fresh Sonnet agent, README only (the registry copy of 0.2.28), `cargo add secretant@0.2.28`, the binary from `cargo install secretant --version 0.2.28`, native Windows paths. crates.io max version, the tag `v0.2.28` on origin and docs.rs `doc_status` (true) were read by the lane before the trial.

| Task | Outcome |
|---|---|
| Library | Worked first time (the README example with its hidden lines made visible). |
| Command line | `init`, `put`, `list`, `run`, `deliver plan/apply/verify` worked first time. A missing parent directory: `plan` says `blocked: the parent directory of <path> does not exist`, `apply` says the target's parent directory does not exist, nothing is created. (One failure was Git Bash rewriting `/c` in a `cmd /c` argument: not the crate.) |
| Refused save | Worked first time with the README's two-handle example and `put_with_retry`. |
| Service use | Reading and the retry pattern found; not found: whether a reader sees later writes, other `ReadUnlock` variants, which error means what. |
| Protection claims | Held: a canary value appeared in no output, error, `--help`, store file, `.prev` or ledger. (The canary used as an entry *name* is shown by `list`, as designed.) |

**Fixed in the README by the PR that records this repeat:** what each `deliver` word and the exit statuses 0, 1 and 2 mean; the ledger file beside the manifest holds no values; a pointer to `docs/SERVICE-GUIDE.md` (new, answers the three service gaps).

**Fixed afterwards in the same PR:** `put` and `rotate` refuse an empty value (test `an_empty_value_is_refused_by_put_and_rotate_and_changes_nothing`; the trial saw that 0.2.28 stored a zero-byte entry from empty input); the README says so, and gives the Git Bash forms of `run` (`cmd //c`, `MSYS_NO_PATHCONV=1`), each run in Git Bash by the lane.
