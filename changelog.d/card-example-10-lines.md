kind: Hub card example fits the 10-line limit
---
`examples/quickstart.rs` is rewritten so `easyants-card.toml` points `example_lines` at a 10-line range (`use`, `fn main`, an assert), and `tests/card_example.rs` now fails when the range is longer than 10 lines.
