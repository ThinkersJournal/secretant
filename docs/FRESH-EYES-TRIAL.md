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
