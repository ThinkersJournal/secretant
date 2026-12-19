# Design note: `run_with_secret` (proposal, no code)

Slice 2 of `docs/DESIGN-VAULT-TOOL.md`. For pm-ants to accept or change before any code. The rule that bounds it: **a value never reaches the agent**, not in a response, a log line, the record file, or an error.

## What the tool does
The agent names a secret and a command; the human approves that pair; the face runs the command with the value handed to it, and returns only the exit status and the command's output after `redactant` has removed the value.

```
run_with_secret { name, argv: [program, args...], deliver_as: env:NAME | stdin | file:<path under an allow-listed root> }
  -> { status: exited(code) | signalled | denied | unavailable | timed_out, output: <redacted text, size-capped> }
```

## Decisions proposed
1. **Approval is per call, never remembered.** The prompt subject is `NAME -> program argv` (the whole argv, shown in full). A one-use grant only; there is no "allow for an hour" for this tool, because the command is the risk, not the path. Needs a new consent kind (`KindId::SecretRun`, `MaxGrant::OneUse`); until it exists, answer `unavailable`.
2. **The value goes by the narrowest channel.** Default `env:NAME` for one child only (not the face's own environment); `stdin` as an option; a file only under an allow-listed root with owner-only mode, removed after the run. Never an argv element: arguments are visible to every process on the machine.
3. **Redaction is a backstop, not the boundary.** The output is run through `redactant` with the value registered in its raw, base64, hex and URL-encoded forms. A command that prints the value in another encoding (reversed, split, hashed with a known salt) defeats any filter, so the human approving the argv is the real control. The doc and the tool description say so plainly.
4. **Bounded.** A wall-clock timeout (default 30 s, host-capped), an output cap (default 64 KiB, cut with a visible marker), no shell: `argv` is run directly, never through `sh -c` or `cmd /c`. The child gets a cleared environment plus `PATH` and the delivered variable; the working directory is the host's allow-listed run directory.
5. **Record.** One line per call in the face's append-only record, written before the run starts: `{time, role, tool, name, program, outcome}`. The argv beyond the program name is recorded as its length only (arguments can themselves carry secrets). A failed write refuses the call.
6. **Wipe.** The value lives in a `SecretValue` for the run and is dropped (and wiped; see `tests/wipe_on_drop.rs`) as soon as the child has been spawned and has read it.

## The required test (written first, red)
A canary secret and a child program that prints it in each form the redactor claims to cover, and one that prints it in a form it does not (reversed): the claimed forms must be absent from the response, the log capture and the record file; the unclaimed form is asserted *present* so that the limit in decision 3 is a tested fact, not a hope. Plus: denied and timed-out runs return no output and write no file; an argv carrying the canary is refused or recorded by length only; the child's environment holds nothing but `PATH` and the delivered variable.

## Open for pm-ants
1. Is per-call approval of the full argv acceptable for an agent loop that may call this often, or should a host be able to pre-approve a fixed argv (never a pattern)?
2. New consent kind from the consent lane, or hold the tool until it exists. Recommend hold: reusing `Secret` would show the human the wrong question.
3. Does capant want the tool's description to carry the decision-3 limit verbatim?

## Ruled by pm-ants 2026-12-19, pending CireSnave's objection
1. Per-call approval of the full argv; no pre-approved argv in slice 2. Deferred: a host pre-approving one EXACT argv (never a pattern), only if a real agent loop shows per-call is too chatty.
2. Hold the tool until the consent kind (`SecretRun`, `OneUse`) exists. SecretRun kind owner: consent lane (user-request crate), ask sent by PM 2026-12-19. Trigger to resume: a user-request release with SecretRun on crates.io.
3. Yes: the tool description carries the decision-3 limit verbatim (redaction is a backstop; the human approving the argv is the control).
Until the kind exists no MCP tool is registered and no release line announces it.

— lane: secretant
