kind: deliver: plan says blocked for an entry that is not in the store
---
`deliver plan` prints `blocked`, with the reason, for a placement whose entry is not in the store or cannot be read from it (`secretant::plan` returns `Action::Blocked`). Every `blocked` and `failed` line has the form `NAME word: reason: TARGET`, and an env-file target ends with the variable in brackets.
