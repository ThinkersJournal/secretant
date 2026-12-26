//! Sentences of `docs/SERVICE-GUIDE.md` that no other test holds.

use secretant::{
    Action, FileStore, KdfParams, Ledger, Placement, ReadConfig, ReadUnlock, SecretReader,
    SecretValue, Store, Target, apply, plan,
};
use std::collections::BTreeMap;
use std::time::Duration;

const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

fn made(dir: &tempfile::TempDir) -> (std::path::PathBuf, FileStore) {
    let path = dir.path().join("s.secretant");
    FileStore::create_with_params(&path, &sv("a long passphrase"), FAST).unwrap();
    let s = FileStore::open(&path, &sv("a long passphrase")).unwrap();
    (path, s)
}

fn config(path: std::path::PathBuf, unlock: ReadUnlock) -> ReadConfig {
    ReadConfig {
        path,
        unlock,
        timeout: Duration::from_secs(30),
    }
}

#[test]
fn an_open_reader_lists_the_names_of_now_not_of_when_it_opened() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut s) = made(&dir);
    s.put("a", sv("one"), BTreeMap::new()).unwrap();
    let r = SecretReader::open(config(
        path,
        ReadUnlock::Passphrase(sv("a long passphrase")),
    ))
    .unwrap();
    assert_eq!(r.list().unwrap(), ["a"]);
    s.put("b", sv("two"), BTreeMap::new()).unwrap();
    assert_eq!(r.list().unwrap(), ["a", "b"]);
    s.delete("a").unwrap();
    assert_eq!(r.list().unwrap(), ["b"]);
}

#[test]
fn plan_and_apply_name_a_missing_parent_directory_in_the_same_words() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut s) = made(&dir);
    s.put("a", sv("one"), BTreeMap::new()).unwrap();
    let manifest = dir.path().join("manifest.json");
    let target = dir.path().join("none").join("out");
    let body = serde_json::json!({"placements": [{"name": "a", "file": target}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let words = |verb: &str, lead: &str| {
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_secretant"))
            .args(["--store"])
            .arg(&path)
            .args(["--passphrase-env", "deliver", verb])
            .arg(&manifest)
            .env("SECRETANT_PASSPHRASE", "a long passphrase")
            .output()
            .unwrap();
        let out = String::from_utf8(o.stdout).unwrap();
        let rest = out
            .trim_end()
            .strip_prefix(lead)
            .unwrap_or_else(|| panic!("{out}"));
        rest.strip_suffix(&format!(": {}", target.display()))
            .unwrap_or_else(|| panic!("{out}"))
            .to_string()
    };
    assert_eq!(words("plan", "a blocked: "), words("apply", "a failed: "));

    // The library says the same two things without words.
    let ledger_path = dir.path().join("l.json");
    let mut ledger = Ledger::open(ledger_path).unwrap();
    let ps = [Placement {
        name: "a".into(),
        target: Target::File(target),
    }];
    assert_eq!(plan(&s, &ledger, &ps), vec![(0, Action::Blocked)]);
    assert!(apply(&s, &mut ledger, &ps)[0].result.is_err());
}

/// The Windows OS wrap needs no feature; the macOS and Linux ones are tested by CI's key store jobs.
#[cfg(windows)]
#[test]
fn a_service_reads_with_the_os_wrap_and_no_passphrase() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut s) = made(&dir);
    s.put("a", sv("one"), BTreeMap::new()).unwrap();
    s.add_os_wrap().unwrap();
    drop(s);
    let r = SecretReader::open(config(path, ReadUnlock::Os)).unwrap();
    assert_eq!(r.get("a").unwrap().expose(), b"one");
}
