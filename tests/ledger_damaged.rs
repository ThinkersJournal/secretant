// SPDX-License-Identifier: MIT OR Apache-2.0
//! The placement ledger read (`Ledger::open`) over a damaged file: a cut-short file is refused with
//! `DeliverError::Io`, and a file with one byte changed is either refused the same way or read with
//! the same number of records.

use secretant::{DeliverError, Ledger};

const GOOD: &str = r#"{
  "placed": [
    {"name": "APP_TOKEN", "target": "file:/run/app/token", "version": 3},
    {"name": "DB_URL", "target": "env:/run/app/.env#DB_URL", "version": 12}
  ]
}"#;

fn open_bytes(bytes: &[u8]) -> Result<Ledger, DeliverError> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ledger.json");
    std::fs::write(&path, bytes).unwrap();
    Ledger::open(&path)
}

#[test]
fn the_undamaged_ledger_reads_both_records() {
    let l = open_bytes(GOOD.as_bytes()).unwrap();
    assert_eq!(l.entries().len(), 2);
}

#[test]
fn a_ledger_cut_short_anywhere_is_refused_with_io() {
    for cut in 0..GOOD.len() {
        assert_eq!(
            open_bytes(&GOOD.as_bytes()[..cut]).err(),
            Some(DeliverError::Io),
            "cut at {cut}"
        );
    }
}

#[test]
fn a_ledger_with_one_byte_changed_is_refused_or_keeps_its_record_count() {
    for i in 0..GOOD.len() {
        let mut b = GOOD.as_bytes().to_vec();
        b[i] ^= 0x01;
        match open_bytes(&b) {
            Err(e) => assert_eq!(e, DeliverError::Io, "byte {i}"),
            Ok(l) => assert_eq!(l.entries().len(), 2, "byte {i}"),
        }
    }
}
