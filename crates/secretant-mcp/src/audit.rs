// SPDX-License-Identifier: MIT OR Apache-2.0
//! The face's tamper-evident trail (feature `audit`): each tool call is also
//! appended to an `auditant` hash-chained trail kept in a SQLite file.
//!
//! What is recorded: the role, the tool, the secret's name, the target path and
//! the outcome word, each marked `#[redact(keep)]`; a field without that mark
//! would be stored as "redacted", never as a value. What is not recorded: any
//! secret value (none reaches this module), the arguments beyond name and path,
//! and who the agent is beyond the configured role. The plain record file stays
//! as it is; this trail is additional, and a failed append fails the call.

use crate::ToolError;
use auditant::{SqliteTrail, typed_event};
use redactant::{Context, Redact};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Redact)]
struct Row<'a> {
    #[redact(keep)]
    role: &'a str,
    #[redact(keep)]
    tool: &'a str,
    #[redact(keep)]
    name: &'a str,
    #[redact(keep)]
    target: &'a str,
    #[redact(keep)]
    outcome: &'a str,
}

/// The trail, open on its SQLite file.
pub struct AuditTrail {
    trail: SqliteTrail,
}

impl AuditTrail {
    /// Open (creating if needed) the trail at `path`.
    pub fn open(path: &Path) -> Result<Self, ToolError> {
        SqliteTrail::open(path)
            .map(|trail| Self { trail })
            .map_err(|_| ToolError::RecordFailed)
    }

    /// Append one call. Names, paths and outcome words only.
    pub fn emit(
        &self,
        role: &str,
        tool: &str,
        name: &str,
        target: &str,
        outcome: &str,
    ) -> Result<(), ToolError> {
        let row = Row {
            role,
            tool,
            name,
            target,
            outcome,
        };
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let event = typed_event(rfc3339_utc(secs), &row, &Context::without_key())
            .map_err(|_| ToolError::RecordFailed)?;
        self.trail
            .emit(event)
            .map(|_| ())
            .map_err(|_| ToolError::RecordFailed)
    }

    /// Verify the whole chain from the first record to the head.
    pub fn verify(&self) -> Result<(), ToolError> {
        self.trail
            .verify_all()
            .map(|_| ())
            .map_err(|_| ToolError::RecordFailed)
    }
}

/// `secs` since the Unix epoch as `YYYY-MM-DDTHH:MM:SSZ` (civil-from-days).
#[must_use]
pub fn rfc3339_utc(secs: u64) -> String {
    let (days, rem) = (secs / 86_400, secs % 86_400);
    let z = i64::try_from(days).unwrap_or(0) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::rfc3339_utc;

    #[test]
    fn dates_are_right() {
        assert_eq!(rfc3339_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(rfc3339_utc(1_781_567_999), "2026-06-15T23:59:59Z");
    }
}
