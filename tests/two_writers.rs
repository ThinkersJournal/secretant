// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two handles open on one store file (two processes, or a service and the command line, behave the same
//! way: each sees the file as of its open). A save refuses with `StoreError::Changed` when the file is no
//! longer the image the handle last read or wrote; the caller reopens and repeats the change.

use secretant::{FileStore, KdfParams, SecretValue, Store, StoreError};
use std::collections::BTreeMap;

const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

fn made(dir: &tempfile::TempDir) -> (std::path::PathBuf, SecretValue) {
    let path = dir.path().join("s.secretant");
    let pw = sv("a long passphrase");
    FileStore::create_with_params(&path, &pw, FAST).unwrap();
    (path, pw)
}

#[test]
fn a_handle_that_is_out_of_date_is_refused_and_the_other_entry_is_kept() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);

    let mut service = FileStore::open(&path, &pw).unwrap();
    let mut cli = FileStore::open(&path, &pw).unwrap();
    service.put("cert_key", sv("one"), BTreeMap::new()).unwrap();
    // The out-of-date handle is told, in words, and wrote nothing.
    let refused = cli.put("api_token", sv("two"), BTreeMap::new());
    assert_eq!(refused, Err(StoreError::Changed));
    assert!(StoreError::Changed.to_string().contains("open it again"));

    // Control: the first handle's entry is on disk, the refused one is not.
    let fresh = FileStore::open(&path, &pw).unwrap();
    assert_eq!(fresh.list(), vec!["cert_key".to_string()]);
    assert_eq!(fresh.get("cert_key").unwrap().expose(), b"one");

    // The refused handle did not keep the write in memory either.
    assert!(cli.get("api_token").is_err());
}

#[test]
fn reopening_then_writing_keeps_both_entries() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);

    let mut service = FileStore::open(&path, &pw).unwrap();
    let mut cli = FileStore::open(&path, &pw).unwrap();
    service.put("cert_key", sv("one"), BTreeMap::new()).unwrap();
    assert_eq!(
        cli.put("api_token", sv("two"), BTreeMap::new()),
        Err(StoreError::Changed)
    );
    // The caller retries on a fresh handle, as the message says.
    let mut cli = FileStore::open(&path, &pw).unwrap();
    cli.put("api_token", sv("two"), BTreeMap::new()).unwrap();

    let fresh = FileStore::open(&path, &pw).unwrap();
    assert_eq!(
        fresh.list(),
        vec!["api_token".to_string(), "cert_key".to_string()]
    );
}

#[test]
fn one_handle_can_write_again_and_again() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    for n in ["a", "b", "c"] {
        s.put(n, sv(n), BTreeMap::new()).unwrap();
    }
    assert_eq!(FileStore::open(&path, &pw).unwrap().list().len(), 3);
}

#[test]
fn a_file_that_is_gone_or_unreadable_or_damaged_refuses_the_save_in_its_own_words() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut store = FileStore::open(&path, &pw).unwrap();
    store.put("a", sv("1"), BTreeMap::new()).unwrap();
    let saved = std::fs::read(&path).unwrap();

    // The file is gone: the change is refused (Changed) and no file is made.
    std::fs::remove_file(&path).unwrap();
    assert_eq!(
        store.put("b", sv("2"), BTreeMap::new()),
        Err(StoreError::Changed)
    );
    assert!(!path.exists());

    // Something that cannot be read as a file sits at the path: a file operation failed (Io).
    std::fs::create_dir(&path).unwrap();
    assert_eq!(
        store.put("b", sv("2"), BTreeMap::new()),
        Err(StoreError::Io)
    );
    std::fs::remove_dir(&path).unwrap();

    // Damaged contents are Corrupt, and putting the saved image back makes the handle current again.
    std::fs::write(&path, b"not a store").unwrap();
    assert_eq!(
        store.put("b", sv("2"), BTreeMap::new()),
        Err(StoreError::Corrupt)
    );
    std::fs::write(&path, saved).unwrap();
    assert_eq!(store.put("b", sv("2"), BTreeMap::new()), Ok(1));
}

#[test]
fn a_reader_never_finds_the_file_absent_or_unreadable_while_another_handle_saves() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let done = Arc::new(AtomicBool::new(false));

    let reader = {
        let (path, pw, done) = (path.clone(), sv("a long passphrase"), done.clone());
        std::thread::spawn(move || {
            let mut opened = 0u32;
            while !done.load(Ordering::SeqCst) {
                // Every open sees a whole store: never "no such store", never damaged.
                FileStore::open(&path, &pw).expect("a reader opens a whole store during saves");
                opened += 1;
            }
            opened
        })
    };

    let mut writer = FileStore::open(&path, &pw).unwrap();
    for i in 0..60 {
        writer
            .put(&format!("K{i}"), sv("v"), BTreeMap::new())
            .unwrap();
    }
    done.store(true, Ordering::SeqCst);
    let opened = reader.join().unwrap();
    // Control: the reader really ran while the saves ran.
    assert!(opened > 0, "the reader never opened the store");
    assert_eq!(FileStore::open(&path, &pw).unwrap().list().len(), 60);
    let _ = pw;
}
