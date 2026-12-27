kind: deliver can be limited to listed directories; retire drops old versions
---
`SECRETANT_DELIVERY_TARGETS` limits the directories `deliver` may write in. `retire NAME --apply` drops the versions replaced `SECRETANT_RETIRE_AFTER_DAYS` days ago or earlier; the setting alone deletes nothing.

`README.md` and `crates/secretant-mcp/README.md` gain sentences on both settings, on what a bundle keeps, and on which `host.json` keys are required, with tests for them. The KDF example comment now says what the parameters are for.
