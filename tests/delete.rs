// SPDX-License-Identifier: MIT OR Apache-2.0
//! Deleting an entry (`docs/DESIGN-DELETE.md`): the value leaves the file, the version number is never
//! reused, a stale handle is refused, and what remains in `.prev` is what the design says.

use secretant::{FileStore, KdfParams, SecretValue, Store, StoreError};
use std::collections::BTreeMap;
use std::fs;

const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};
const CANARY: &str = "CANARY-delete-8e41c7";

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

fn made(dir: &tempfile::TempDir) -> (std::path::PathBuf, SecretValue) {
    let path = dir.path().join("s.secretant");
    let pw = sv("a long passphrase");
    FileStore::create_with_params(&path, &pw, FAST).unwrap();
    (path, pw)
}

fn prev(path: &std::path::Path) -> std::path::PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".prev");
    p.into()
}

#[test]
fn delete_removes_the_entry_and_no_value_remains_in_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("db", sv("old"), BTreeMap::new()).unwrap();
    s.put("db", sv(CANARY), BTreeMap::new()).unwrap();
    s.put("keep", sv("other"), BTreeMap::new()).unwrap();

    assert_eq!(s.delete("db"), Ok(2));
    assert_eq!(s.get("db").err(), Some(StoreError::NotFound));
    assert_eq!(s.list(), vec!["keep".to_string()]);

    // reopened: still gone, the other entry is untouched
    let again = FileStore::open(&path, &pw).unwrap();
    assert_eq!(again.get("db").err(), Some(StoreError::NotFound));
    assert_eq!(again.get("keep").unwrap().expose(), b"other");
    // the tombstone holds a name, a version and a time, never a value
    let gone = again.deleted();
    assert_eq!(gone.len(), 1);
    assert_eq!((gone[0].name.as_str(), gone[0].last_version), ("db", 2));
    assert!(!format!("{gone:?}").contains(CANARY));
}

#[test]
fn delete_of_an_unknown_name_is_not_found_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("db", sv("x"), BTreeMap::new()).unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(s.delete("nope"), Err(StoreError::NotFound));
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn a_put_after_a_delete_continues_after_the_last_version() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("db", sv("one"), BTreeMap::new()).unwrap();
    s.put("db", sv("two"), BTreeMap::new()).unwrap();
    s.delete("db").unwrap();
    assert_eq!(s.put("db", sv("three"), BTreeMap::new()), Ok(3));
    assert!(
        s.deleted().is_empty(),
        "the tombstone goes when the name is back"
    );
    // the same through put_many
    s.delete("db").unwrap();
    assert_eq!(
        s.put_many(vec![("db".into(), sv("four"), BTreeMap::new())]),
        Ok(vec![4])
    );
    // and it holds across a reopen
    let mut r = FileStore::open(&path, &pw).unwrap();
    r.delete("db").unwrap();
    let mut r2 = FileStore::open(&path, &pw).unwrap();
    assert_eq!(r2.put("db", sv("five"), BTreeMap::new()), Ok(5));
}

#[test]
fn a_stale_handle_cannot_delete() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut a = FileStore::open(&path, &pw).unwrap();
    a.put("db", sv("one"), BTreeMap::new()).unwrap();
    let mut c = FileStore::open(&path, &pw).unwrap();
    let mut d = FileStore::open(&path, &pw).unwrap();
    c.put("db2", sv("y"), BTreeMap::new()).unwrap();
    // d's image is out of date: its delete is refused and the entry survives
    assert_eq!(d.delete("db"), Err(StoreError::Changed));
    let fresh = FileStore::open(&path, &pw).unwrap();
    assert!(fresh.list().contains(&"db".to_string()));
    assert!(fresh.deleted().is_empty());
}

#[test]
fn previous_generation_still_holds_the_entry_until_it_is_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("db", sv(CANARY), BTreeMap::new()).unwrap();
    s.delete("db").unwrap();
    // stated behaviour: .prev is the file as it was before the delete
    let old = FileStore::open(prev(&path), &pw).unwrap();
    assert_eq!(old.get("db").unwrap().expose(), CANARY.as_bytes());
    s.drop_previous().unwrap();
    assert!(!prev(&path).exists());
    assert!(FileStore::open(&path, &pw).unwrap().list().is_empty());
    // dropping a generation that is not there is not an error
    s.drop_previous().unwrap();
}

#[test]
fn a_store_that_never_deleted_has_no_deleted_field_and_import_does_not_reuse_numbers() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("db", sv("one"), BTreeMap::new()).unwrap();
    assert!(s.deleted().is_empty());

    // a bundle-like source holding db at versions 1 and 2, imported after db was deleted here
    let other = dir.path().join("src.secretant");
    let mut src = FileStore::create_with_params(&other, &pw, FAST).unwrap();
    src.put("db", sv("a"), BTreeMap::new()).unwrap();
    src.put("db", sv("b"), BTreeMap::new()).unwrap();
    s.delete("db").unwrap();
    let src = FileStore::open(&other, &pw).unwrap();
    let report = s
        .apply_import(&src, secretant::ImportConflict::Refuse)
        .unwrap();
    assert_eq!(report.added, 1);
    // one new version after the deleted entry's last (1), carrying the source's latest value
    assert_eq!(s.get_version("db", 2).unwrap().expose(), b"b");
    assert_eq!(s.get_version("db", 1).err(), Some(StoreError::NotFound));
    assert!(s.deleted().is_empty());
}

#[test]
fn a_store_that_does_not_implement_delete_says_unsupported() {
    struct NoDelete;
    impl Store for NoDelete {
        fn put(
            &mut self,
            _: &str,
            _: SecretValue,
            _: BTreeMap<String, String>,
        ) -> Result<u32, StoreError> {
            Ok(1)
        }
        fn get(&self, _: &str) -> Result<SecretValue, StoreError> {
            Err(StoreError::NotFound)
        }
        fn get_version(&self, _: &str, _: u32) -> Result<SecretValue, StoreError> {
            Err(StoreError::NotFound)
        }
        fn list(&self) -> Vec<String> {
            Vec::new()
        }
        fn describe(&self, _: &str) -> Result<secretant::EntryInfo, StoreError> {
            Err(StoreError::NotFound)
        }
    }
    assert_eq!(NoDelete.delete("x"), Err(StoreError::Unsupported));
}

#[test]
fn the_file_says_format_2_only_while_a_deleted_name_is_recorded() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let fmt = || FileStore::inspect(&path).unwrap().format;
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("db", sv("one"), BTreeMap::new()).unwrap();
    assert_eq!(fmt(), 1, "a store that never deleted is format 1");
    s.delete("db").unwrap();
    assert_eq!(fmt(), 2, "a recorded deletion is format 2");
    // a reader of this release opens format 2, and the entry is gone
    assert!(FileStore::open(&path, &pw).unwrap().list().is_empty());
    // putting the name back removes the last record: format 1 again
    s.put("db", sv("two"), BTreeMap::new()).unwrap();
    assert_eq!(fmt(), 1);
    // a file that says an unknown format is still refused
    fs::write(
        &path,
        b"{\"format\":3,\"wraps\":[],\"nonce\":\"\",\"ciphertext\":\"\"}",
    )
    .unwrap();
    assert_eq!(
        FileStore::open(&path, &pw).err(),
        Some(StoreError::UnsupportedFormat)
    );
}

#[test]
fn dropping_the_previous_generation_reports_a_file_that_cannot_be_removed() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let s = FileStore::open(&path, &pw).unwrap();
    // Nothing there: fine.
    assert_eq!(s.drop_previous(), Ok(()));
    // A directory in its place cannot be removed as a file: an Io error, not a silent success.
    fs::create_dir(prev(&path)).unwrap();
    assert_eq!(s.drop_previous(), Err(StoreError::Io));
}
