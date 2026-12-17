kind: Agent-facing tool can keep a tamper-evident audit trail
---
`secretant-mcp` gains an off-by-default `audit` feature: `HostConfig::with_audit_trail` also appends every tool call (role, tool, name, target, outcome word) to a hash-chained `auditant` 0.3.1 trail in a SQLite file, and `AuditTrail::verify` checks the chain. `crates/secretant-mcp/tests/audit_trail.rs` verifies the chain and scans the trail files for the planted value in four forms (the same scan finds it in the delivered file). The store crate does not depend on it.
