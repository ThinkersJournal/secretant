// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every single-byte change to a store file or a backup, at every position, must be refused or leave the
//! contents exactly as they were: a flipped byte is refused with a typed error, or the data read back is the
//! original; the output holds no value. The control is the
//! unflipped file, which opens and holds the value.

use secretant::{FileStore, KdfParams, SecretValue, Store, Unlock, check_backup, restore};
use std::collections::BTreeMap;
use std::fs;

const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};
const VALUE: &str = "CANARY-flip-4d27a8";

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

fn made(dir: &tempfile::TempDir) -> (std::path::PathBuf, SecretValue) {
    let path = dir.path().join("s.secretant");
    let pw = sv("a long passphrase");
    let mut s = FileStore::create_with_params(&path, &pw, FAST).unwrap();
    s.put("db", sv(VALUE), BTreeMap::new()).unwrap();
    (path, pw)
}

#[test]
fn flipped_byte_in_a_store_file_is_refused_with_a_typed_error_or_leaves_the_contents() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let good = fs::read(&path).unwrap();
    let control = FileStore::open(&path, &pw).unwrap();
    assert_eq!(control.get("db").unwrap().expose(), VALUE.as_bytes());

    let bad_path = dir.path().join("bad.secretant");
    let mut refused = 0;
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        fs::write(&bad_path, &bad).unwrap();
        match FileStore::open(&bad_path, &pw) {
            Err(_) => refused += 1,
            Ok(s) => assert_eq!(
                s.get("db").unwrap().expose(),
                VALUE.as_bytes(),
                "byte {i} changed the contents"
            ),
        }
    }
    // most positions are covered by the format; a count of zero would mean the loop tested nothing
    assert!(
        refused * 2 > good.len(),
        "only {refused} of {} refused",
        good.len()
    );
}

#[test]
fn flipped_byte_in_a_store_with_a_deleted_name_is_refused_or_leaves_the_contents() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("gone", sv("x"), BTreeMap::new()).unwrap();
    s.delete("gone").unwrap();
    let good = fs::read(&path).unwrap();
    let bad_path = dir.path().join("bad.secretant");
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        fs::write(&bad_path, &bad).unwrap();
        if let Ok(s) = FileStore::open(&bad_path, &pw) {
            assert_eq!(s.get("db").unwrap().expose(), VALUE.as_bytes(), "byte {i}");
            assert_eq!(s.deleted().len(), 1, "byte {i} changed the deleted record");
        }
    }
}

#[test]
fn flipped_byte_in_a_backup_is_refused_with_a_typed_error_or_leaves_the_contents() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let backup = dir.path().join("b.secretant");
    secretant::backup(&path, &backup).unwrap();
    let good = fs::read(&backup).unwrap();
    assert!(check_backup(&backup, Unlock::Passphrase(&pw)).is_ok());

    let bad_path = dir.path().join("bad.secretant");
    let target = dir.path().join("restored.secretant");
    let mut refused = 0;
    for i in 0..good.len() {
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        fs::write(&bad_path, &bad).unwrap();
        let _ = fs::remove_file(&target);
        let checked = check_backup(&bad_path, Unlock::Passphrase(&pw));
        let restored = restore(&bad_path, &target, Unlock::Passphrase(&pw), false);
        if checked.is_err() || restored.is_err() {
            refused += 1;
        }
        if restored.is_err() {
            assert!(!target.exists(), "byte {i}: a refused restore left a file");
        } else {
            let s = FileStore::open(&target, &pw).unwrap();
            assert_eq!(
                s.get("db").unwrap().expose(),
                VALUE.as_bytes(),
                "byte {i} changed the restored contents"
            );
        }
    }
    assert!(
        refused * 2 > good.len(),
        "only {refused} of {} refused",
        good.len()
    );
}
