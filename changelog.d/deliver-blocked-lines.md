kind: deliver: plan says blocked for an entry that is not in the store, verify says version-gone
---
`deliver plan` prints `blocked`, with the reason, for a placement whose entry is not in the store or cannot be read from it (`secretant::plan` returns `Action::Blocked`). Every `blocked` and `failed` line has the form `NAME word: reason: TARGET`, and an env-file target ends with the variable in brackets. `verify` reports `version-gone` (`secretant::State::VersionGone`) when a target differs from the latest value and the version the ledger placed there is no longer in the store.
