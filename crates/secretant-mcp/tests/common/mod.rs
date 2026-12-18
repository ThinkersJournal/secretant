// SPDX-License-Identifier: MIT OR Apache-2.0
//! Shared by the integration tests: a temporary directory whose path is already the canonical one.
//!
//! The face compares a typed path with the canonical path character for character and refuses an 8.3 short
//! name (that is the rule under test). On a Windows runner `TEMP` is such a short name
//! (`C:\Users\RUNNER~1\...`), so a test that builds its paths from `tempfile::tempdir()` would be refused
//! for a reason that has nothing to do with what it checks.

#![allow(
    dead_code,
    reason = "each test file uses some of these helpers, never all"
)]

use std::path::PathBuf;

fn canonical_temp_base() -> PathBuf {
    let real = std::fs::canonicalize(std::env::temp_dir()).expect("the temp directory exists");
    let text = real.to_string_lossy();
    match text.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => real,
    }
}

pub fn tempdir() -> tempfile::TempDir {
    tempfile::Builder::new()
        .tempdir_in(canonical_temp_base())
        .expect("a temporary directory")
}
