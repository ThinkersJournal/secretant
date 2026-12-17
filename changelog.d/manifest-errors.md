kind: A bad deliver or cloudflare manifest says which field is wrong
---
`secretant deliver` and `secretant cloudflare` no longer answer "the manifest is not valid" for every problem: the message now says the JSON is malformed (with line and column), or which list or field is missing or has the wrong type (for example `placements[0] needs "name"`). The sentence is built from field names and list positions only, so a value placed in the wrong field is never echoed. `tests/cli.rs` covers nine bad manifests and checks that the README manifest example is a working manifest.
