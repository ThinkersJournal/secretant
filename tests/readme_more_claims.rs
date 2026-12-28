// SPDX-License-Identifier: MIT OR Apache-2.0
//! README sentences listed as untested in `docs/CLAIMS.md`: a test is named for what the README promises.

use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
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

fn unhex(v: &serde_json::Value) -> Vec<u8> {
    let s = v.as_str().unwrap();
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}

fn open_xchacha(key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Vec<u8> {
    let c = XChaCha20Poly1305::new_from_slice(key).unwrap();
    let n = XNonce::try_from(nonce).unwrap();
    c.decrypt(&n, Payload { msg: sealed, aad }).unwrap()
}

/// Reads a store by hand, as `docs/FORMAT.md` says, with the two algorithms the README names.
#[test]
fn a_store_opens_by_hand_with_argon2id_and_xchacha20_poly1305() {
    let dir = tempfile::tempdir().unwrap();
    let (path, pw) = made(&dir);
    FileStore::open(&path, &pw)
        .unwrap()
        .put("db", sv("one"), BTreeMap::new())
        .unwrap();
    let file: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let wrap = &file["wraps"][0];
    let cost = |k: &str| u32::try_from(wrap["kdf"][k].as_u64().unwrap()).unwrap();
    let params = argon2::Params::new(cost("m_kib"), cost("t"), cost("p"), Some(32)).unwrap();
    let argon = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut wrap_key = [0u8; 32];
    argon
        .hash_password_into(b"a long passphrase", &unhex(&wrap["salt"]), &mut wrap_key)
        .unwrap();
    let data_key = open_xchacha(
        &wrap_key,
        &unhex(&wrap["nonce"]),
        b"secretant-1-wrap",
        &unhex(&wrap["wrapped"]),
    );
    let plain = open_xchacha(
        &data_key,
        &unhex(&file["nonce"]),
        b"secretant-1-data",
        &unhex(&file["ciphertext"]),
    );
    let payload: serde_json::Value = serde_json::from_slice(&plain).unwrap();
    assert_eq!(payload["entries"]["db"][0]["value"], "6f6e65");
}

#[test]
fn a_delete_record_gives_the_time_of_the_delete_in_unix_seconds() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.secretant");
    let pass = sv(PASS);
    FileStore::create_with_params(&path, &pass, FAST).unwrap();
    let mut s = FileStore::open(&path, &pass).unwrap();
    s.put("A", sv("one"), BTreeMap::new()).unwrap();
    let now = || {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    };
    let before = now();
    s.delete("A").unwrap();
    let after = now();
    let gone = s.deleted();
    let at = gone[0].at;
    assert!((before..=after).contains(&at), "{before} {at} {after}");
    let o = run(&path, &["list", "--deleted"]);
    assert!(o.status.success());
    assert_eq!(
        String::from_utf8_lossy(&o.stdout).trim_end(),
        format!("A deleted (last version 1, at {at})")
    );
}

#[test]
fn passphrase_env_takes_no_name() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.secretant");
    let o = run(&path, &["SECRETANT_PASSPHRASE", "init"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(!path.exists());
    let o = run(&path, &["init"]);
    assert_eq!(o.status.code(), Some(0));
    assert!(path.exists());
}
