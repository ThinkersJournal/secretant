kind: Delivery says which target failed and why; plan no longer says create for an unwritable target
---
`secretant deliver` now prints the target path after a failure, says "the target's parent directory does not exist" when that is the cause, and `plan` reports such a placement as `blocked` (exit 1) instead of `create`, so plan and apply agree. On Windows a Git Bash style path such as `/c/Users/...` in a manifest is named as the problem. `Action` gains `Blocked` and `DeliverError` gains `ParentMissing` (both `#[non_exhaustive]`). No value is ever printed.
