# secretant-mcp (not published)

The agent face of SecretAnt. An agent reaches the store through four tools: `list_names`, `ledger_read`, `verify_placement` and `deliver`. None returns a value. Each placement in a result has `status`, and for a refusal a fixed `hint` saying what to change (the hint is a sentence from a table, never built from the request, the path or the store). The words:

| Status | Meaning, and what to do |
|---|---|
| `placed` | `deliver` wrote the file and read it back. |
| `in-sync` | The file holds the current value and is owner-only. |
| `stale` | The store has a newer version than the file; `deliver` again. |
| `drifted` | The file was changed by hand after it was placed; `deliver` again. |
| `missing` | The file is not there; `deliver` creates it. |
| `loose-perms` | The file is readable by more than its owner; `deliver` again. |
| `unreadable` | The file or the ledger could not be read. |
| `bad-path` | Send the full path spelled exactly as the system spells it: same upper and lower case, the long name and not an 8.3 short name such as `PROGRA~1`, no `..`, no doubled separators, in a directory that exists. |
| `path-not-allowed` | The directory is outside every allowed folder, or the target is a link or a folder. |
| `out-of-scope` | This role may not use that name; `list_names` shows the names it may. |
| `no-such-name` | The store has no secret by that name. |
| `denied` | The person declined the placement. |
| `timed-out` | The person did not answer in time; ask again. |
| `approval-unavailable` | No way to ask the person is available; nothing was placed. |
| `record-failed` | The record of the call could not be written, so nothing was done. |
| `not-private` | The file did not end up owner-only, so the placement was not kept. |
| `unsupported` | That secret cannot be placed in that kind of target. |
| `store-error` | The store could not be opened or read; the person who runs it must check it. |
| `io` | The file could not be read or written. |
| `bad-request` | Each placement needs a `name` and an absolute `path` (and a `var` for an environment file). |
