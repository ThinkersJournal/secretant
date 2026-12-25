// SPDX-License-Identifier: MIT OR Apache-2.0
//! README sentences listed as untested in `docs/CLAIMS.md`: a test is named for what the README promises.

use secretant::{
    FileStore, KdfParams, ReadConfig, ReadError, ReadUnlock, SecretReader, SecretValue, Store,
};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

const PASS: &str = "CANARY-pass-2b9d51e0aa";
const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

fn prev(path: &Path) -> PathBuf {
    let mut p = path.as_os_str().to_owned();
    p.push(".prev");
    p.into()
}

fn made(dir: &tempfile::TempDir) -> (PathBuf, SecretValue) {
    let path = dir.path().join("s.secretant");
    let pw = sv("a long passphrase");
    FileStore::create_with_params(&path, &pw, FAST).unwrap();
    (path, pw)
}

fn run(store: &Path, args: &[&str]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_secretant"))
        .arg("--store")
        .arg(store)
        .arg("--passphrase-env")
        .args(args)
        .env("SECRETANT_PASSPHRASE", PASS)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(b"");
    child.wait_with_output().unwrap()
}

#[test]
fn a_recovery_key_is_added_only_at_init() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store.json");
    assert!(run(&store, &["init"]).status.success());
    let before = std::fs::read(&store).unwrap();

    let again = run(&store, &["init", "--recovery"]);
    assert_eq!(again.status.code(), Some(1));
    assert!(again.stdout.is_empty(), "no key is printed");
    assert!(String::from_utf8_lossy(&again.stderr).contains("a store already exists at that path"));
    assert_eq!(std::fs::read(&store).unwrap(), before);
}

#[test]
fn the_next_save_after_a_delete_leaves_a_prev_without_the_entry() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    s.put("gone", sv("one"), BTreeMap::new()).unwrap();
    s.put("kept", sv("two"), BTreeMap::new()).unwrap();
    s.delete("gone").unwrap();
    let in_prev = || FileStore::open(prev(&path), &pw).unwrap().list();
    assert_eq!(in_prev(), ["gone", "kept"], "held until a later save");

    s.put("kept", sv("three"), BTreeMap::new()).unwrap();
    assert_eq!(in_prev(), ["kept"]);
}

#[test]
fn a_deleted_record_is_never_pruned_and_the_format_stays_2_while_one_remains() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    let mut s = FileStore::open(&path, &pw).unwrap();
    for name in ["a", "b"] {
        s.put(name, sv("v"), BTreeMap::new()).unwrap();
        s.delete(name).unwrap();
    }
    for i in 0..50 {
        s.put("busy", sv(&i.to_string()), BTreeMap::new()).unwrap();
    }
    let format = || FileStore::inspect(&path).unwrap().format;
    let names = |s: &FileStore| s.deleted().into_iter().map(|t| t.name).collect::<Vec<_>>();
    let mut s = FileStore::open(&path, &pw).unwrap();
    assert_eq!(names(&s), ["a", "b"]);
    assert_eq!(format(), 2);

    s.put("a", sv("back"), BTreeMap::new()).unwrap();
    assert_eq!(names(&s), ["b"]);
    assert_eq!(format(), 2, "one record remains");
    s.put("b", sv("back"), BTreeMap::new()).unwrap();
    assert!(names(&s).is_empty());
    assert_eq!(format(), 1);
}

#[test]
fn a_get_and_a_list_are_bounded_by_the_timeout_too() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    FileStore::open(&path, &pw)
        .unwrap()
        .put("db", sv("one"), BTreeMap::new())
        .unwrap();
    let reader = |timeout| {
        SecretReader::open(ReadConfig {
            path: path.clone(),
            unlock: ReadUnlock::Passphrase(sv("a long passphrase")),
            timeout,
        })
    };
    let short = reader(Duration::from_millis(100)).unwrap();
    assert!(
        short.get("db").is_ok(),
        "control: quick while the store is cheap"
    );

    // The same entry in a store that takes far longer than the bound to unlock.
    let slow = dir.path().join("slow.secretant");
    let costly = KdfParams {
        m_kib: 64 * 1024,
        t: 10,
        p: 1,
    };
    FileStore::create_with_params(&slow, &pw, costly)
        .unwrap()
        .put("db", sv("one"), BTreeMap::new())
        .unwrap();
    std::fs::rename(&slow, &path).unwrap();

    assert_eq!(short.get("db").err(), Some(ReadError::TimedOut));
    assert_eq!(short.list().err(), Some(ReadError::TimedOut));
}
