kind: Dependencies refreshed to their latest versions
---
`windows-sys` 0.101, `configurant` (dev) 0.12.2, `rmcp` 3.15.0, `with-secret` and `user-request` 0.18, `clap`, `getrandom`, `serde`, `zeroize`, `tokio` and the keyring store crates updated. `lane-state` stays at 0.36 because `with-secret` 0.18 requires it. `cargo check --workspace --all-targets --all-features` passes on Windows; the other targets are left to CI. No behaviour change.
