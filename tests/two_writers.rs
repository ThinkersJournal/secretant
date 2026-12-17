// SPDX-License-Identifier: MIT OR Apache-2.0
//! Two handles open on one store file (two processes, or a service and the CLI, behave the same way: each
//! holds its own in-memory copy and `save` rewrites the whole file). This pins what happens today, so a
//! consumer writing from a running service knows the limit: there is no lock and no reload, so the second
//! writer's save replaces the file with its own view and the first writer's new entry is gone.

use secretant::{FileStore, KdfParams, SecretValue, Store};
use std::collections::BTreeMap;

const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

#[test]
fn the_second_of_two_open_writers_overwrites_the_first_writers_entry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.secretant");
    let pw = sv("a long passphrase");
    FileStore::create_with_params(&path, &pw, FAST).unwrap();

    let mut service = FileStore::open(&path, &pw).unwrap();
    let mut cli = FileStore::open(&path, &pw).unwrap();
    service.put("cert_key", sv("one"), BTreeMap::new()).unwrap();
    cli.put("api_token", sv("two"), BTreeMap::new()).unwrap();

    // Control: each writer sees its own write.
    assert_eq!(service.get("cert_key").unwrap().expose(), b"one");
    assert_eq!(cli.get("api_token").unwrap().expose(), b"two");

    // On disk only the last save survives: the first writer's entry was lost, with no error to either.
    let fresh = FileStore::open(&path, &pw).unwrap();
    assert_eq!(fresh.list(), vec!["api_token".to_string()]);
    assert!(fresh.get("cert_key").is_err());
}

#[test]
fn a_writer_that_reopens_before_each_write_keeps_both_entries() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.secretant");
    let pw = sv("a long passphrase");
    FileStore::create_with_params(&path, &pw, FAST).unwrap();

    FileStore::open(&path, &pw)
        .unwrap()
        .put("cert_key", sv("one"), BTreeMap::new())
        .unwrap();
    FileStore::open(&path, &pw)
        .unwrap()
        .put("api_token", sv("two"), BTreeMap::new())
        .unwrap();

    let fresh = FileStore::open(&path, &pw).unwrap();
    assert_eq!(
        fresh.list(),
        vec!["api_token".to_string(), "cert_key".to_string()]
    );
}
