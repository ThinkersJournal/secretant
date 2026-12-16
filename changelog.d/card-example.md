kind: Hub card example is the whole runnable file
---
`easyants-card.toml` now points `example_lines` at all of `examples/quickstart.rs` (with its `use` and `fn main`), the install snippet no longer pins a version, and `tests/card_example.rs` reads the card and runs the example. `serde_json` is updated to 1.0.157 and the portfolio CI workflow is pinned to coderipper 0.52.2.
