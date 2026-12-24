kind: messages: the bundle prompt and the `denied` hint say what to change
---
With no terminal for the bundle passphrase, `export` and `import` now name `--bundle-passphrase-stdin`. In a build without the `hello` feature, `secretant-mcp`'s `denied` hint now says so and names the features to build with.

`secretant` and `secretant-mcp` require `redactant` 0.1.25.

`secretant` requires `rpassword` 8.0.0 and `secretant-mcp` requires `auditant` 0.7.1.
