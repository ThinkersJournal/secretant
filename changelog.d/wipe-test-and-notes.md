kind: Test that SecretValue is wiped when freed; design note for run_with_secret
---
`tests/wipe_on_drop.rs` observes the wipe: a counting global allocator reads one distinctively sized buffer as it is freed, with a plain `Vec` of the same size as the positive control; replacing the wrapped secret with a plain `Vec` makes it fail. `docs/DESIGN-RUN-WITH-SECRET.md` is a no-code proposal for slice 2 of the vault tool. A tracked sweep note moved out of the repository, and the portfolio CI workflow is pinned to coderipper 0.52.4.
