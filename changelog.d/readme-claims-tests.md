kind: README: the default build's package count is given per platform
---
The default build has 50 packages in its normal dependency tree on Windows and 49 on Linux and macOS, and `README.md` now says both. `tests/readme_claims.rs` checks those numbers and more of the README's sentences about `init`, the recovery key, `.prev`, empty values, `restore-test`, `import` and the crate package.
