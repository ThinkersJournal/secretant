# secretant-mcp (not published)

The agent face of SecretAnt. An agent reaches the store through four tools: `list_names`, `ledger_read`, `verify_placement` and `deliver`. None returns a value. Each placement in a result has `status`, and for a refusal a fixed `hint` saying what to change (the hint is a sentence from a table, never built from the request, the path or the store). The words:

| Status | Meaning, and what to do |
|---|---|
| `placed` | `deliver` wrote the file and read it back. |
| `in-sync` | The file holds the current value and is owner-only. |
| `stale` | The store has a newer version than the file; `deliver` again. |
| `drifted` | The file was changed by hand after it was placed; `deliver` again. |
| `version-gone` | The version last placed is no longer in the store (the name was deleted and put again, or an older backup restored), so the file cannot be compared with it; `deliver` to place the current value. |
| `missing` | The file is not there; `deliver` creates it. |
| `loose-perms` | The file is readable by more than its owner; `deliver` again. |
| `unreadable` | The file or the ledger could not be read, or (from `verify_placement`) the store has no secret by that name. |
| `bad-path` | Send the full path spelled exactly as the system spells it: same upper and lower case, the long name and not an 8.3 short name such as `PROGRA~1`, no `..`, no doubled separators, in a directory that exists. |
| `path-not-allowed` | The directory is outside every allowed folder, the folder is not marked `agent_unreadable`, or the target is a link or a folder. |
| `out-of-scope` | This role may not use that name; `list_names` shows the names it may. |
| `no-such-name` | The store has no secret by that name (answered by `deliver` after the person approved the placement). |
| `denied` | The person declined the placement, or this build has no approval prompt (built without `hello`, every `deliver` is refused this way; build with `--features stdio,hello`). |
| `timed-out` | The person did not answer in time; ask again. |
| `approval-unavailable` | No way to ask the person is available; nothing was placed. |
| `record-failed` | The record of the call could not be written, so nothing was done. |
| `not-private` | The file did not end up owner-only, so the placement was not kept. |
| `unsupported` | That secret cannot be placed in that kind of target. |
| `store-error` | The store could not be opened or read; the person who runs it must check it. |
| `io` | The file could not be read or written. |
| `bad-request` | Each placement needs a `name` and an absolute `path` (and a `var` for an environment file). |

## What a result looks like

Each tool answers with one JSON object. `verify_placement` and `deliver` answer `{"placements": [...]}`, one entry per placement in the order asked, each with `name`, `path`, a `status` word, `version` (a number for `placed`, otherwise `null`) and, only for a status that asks you to change something, a one-sentence `hint`:

    {"placements": [
      {"name": "APP_TOKEN", "path": "C:/run/app/token", "status": "placed", "version": 3},
      {"name": "APP_NEW", "path": "C:/run/app/new", "status": "missing", "version": null,
       "hint": "the file is not there; deliver to create it"}]}

An answer never holds a secret value, and a `hint` is a fixed sentence, never built from the store or from what you sent. A call that fails as a whole answers `{"error": "<word>"}` with a word from the table above.

## When the store errors

`store-error` means the person's store could not be opened or read (locked, moved, damaged). Nothing was placed and retrying the same call does not help: tell the person, who runs `secretant --store <path> list` to see what is wrong. `io` means a file or the ledger could not be read or written: check the directory and the file's permissions, then call again.

## Delivering twice

`deliver` is safe to repeat. A call writes the store's latest value to each path and answers `placed` with that version; the same call again writes the same value again and answers the same. The person is asked each time, so call `verify_placement` first and `deliver` only for a status other than `in-sync`.

## Running it

The crate is a workspace member of the SecretAnt repository and is not on crates.io, so build it from a checkout: `cargo build -p secretant-mcp --features stdio` (the server needs `stdio`; add `hello` on Windows for the approval prompt, `audit` for the hash-chained trail). The binary is `secretant-mcp` and speaks MCP over stdio only, with no network transport:

    secretant-mcp --config host.json

The person who owns the machine writes `host.json`; an agent never supplies it. Every key is required except a root's `agent_unreadable`, which is `false` when left out; an unknown key is refused:

    {"role": "deploy", "prefixes": ["APP_"], "store": "C:/ops/store.json",
     "ledger": "C:/ops/ledger.json", "record": "C:/ops/record.log",
     "roots": [{"path": "C:/run/app", "agent_unreadable": true}]}

`prefixes` are the secret-name prefixes this role may see; `roots` are the only folders a placement may go into. A root is usable only with `"agent_unreadable": true`, which the person sets to say the agent's own file tools cannot read that folder; with `false` every placement into it answers `path-not-allowed`, because a secret placed where the agent can read it back would be a value returned by another route. The store must already exist and carry the operating-system wrap: make it with the command line, `secretant --store C:/ops/store.json --passphrase-stdin init --add-os` (a passphrase on the first line of standard input when there is no terminal; the same file as `store` above; see the SecretAnt README). The ledger and the record are created if missing. The store is opened with the OS unlock (the Windows wrap), never a passphrase from an argument, the environment or this file, and the server exits at start if it cannot. Build it without `hello` and every `deliver` is refused with `denied`; `list_names`, `ledger_read` and `verify_placement` still work.

`list_names` and `ledger_read` take no arguments; `ledger_read` answers `{"rows": [{"name", "target", "version"}]}`, `{"rows": []}` when nothing was placed. A `deliver` or `verify_placement` with no placements answers `{"placements": []}`. `verify_placement` and `deliver` take `{"placements": [{"name": "APP_TOKEN", "path": "C:/run/app/token"}]}`; add `"var"` for a placement into an environment file.

The server is the standard MCP stdio server: it reads and writes newline-delimited JSON-RPC on stdin and stdout, so any MCP client can start it as `secretant-mcp --config host.json`. Placing a secret needs a person to approve each placement on the machine (Windows Hello); there is no non-interactive approval.
