// SPDX-License-Identifier: MIT OR Apache-2.0
//! The words a placement can come back with, and what each is for: `verify_placement` says in-sync, stale,
//! drifted or missing; a failing store is `store-error`, not a missing name; a refusal carries a fixed hint.
mod common;

use secretant::{EntryInfo, FileStore, KdfParams, SecretValue, Store, StoreError, Unlock};
use secretant_mcp::{AllowRoot, Decision, Face, HostConfig, PlacementApprover, PlacementRequest};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};
const CANARY: &str = "CANARY-words-7c40e1d2";

/// Approves, and counts how often the person was asked.
struct Yes(Arc<AtomicUsize>);
impl PlacementApprover for Yes {
    fn approve(&self, _: &PlacementRequest) -> Decision {
        self.0.fetch_add(1, Ordering::SeqCst);
        Decision::Approved
    }
}

/// A store that opens fine and then cannot read: the failure is not "no such name".
struct Broken(FileStore);
impl Store for Broken {
    fn put(
        &mut self,
        name: &str,
        value: SecretValue,
        metadata: BTreeMap<String, String>,
    ) -> Result<u32, StoreError> {
        self.0.put(name, value, metadata)
    }
    fn get(&self, _: &str) -> Result<SecretValue, StoreError> {
        Err(StoreError::Corrupt)
    }
    fn get_version(&self, _: &str, _: u32) -> Result<SecretValue, StoreError> {
        Err(StoreError::Corrupt)
    }
    fn list(&self) -> Vec<String> {
        self.0.list()
    }
    fn describe(&self, name: &str) -> Result<EntryInfo, StoreError> {
        self.0.describe(name)
    }
}

/// A store whose second read disagrees with its first: what was written no longer matches what the store
/// holds when the face checks it afterwards.
struct Flaky(FileStore, std::cell::Cell<u32>);
impl Store for Flaky {
    fn put(
        &mut self,
        name: &str,
        value: SecretValue,
        metadata: BTreeMap<String, String>,
    ) -> Result<u32, StoreError> {
        self.0.put(name, value, metadata)
    }
    fn get(&self, name: &str) -> Result<SecretValue, StoreError> {
        self.1.set(self.1.get() + 1);
        if self.1.get() == 1 {
            self.0.get(name)
        } else {
            Ok(SecretValue::from_string("CANARY-words-other".into()))
        }
    }
    fn get_version(&self, name: &str, version: u32) -> Result<SecretValue, StoreError> {
        self.0.get_version(name, version)
    }
    fn list(&self) -> Vec<String> {
        self.0.list()
    }
    fn describe(&self, name: &str) -> Result<EntryInfo, StoreError> {
        self.0.describe(name)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Plain,
    Broken,
    Flaky,
}

struct Rig {
    _dir: tempfile::TempDir,
    store: PathBuf,
    safe: PathBuf,
    face: Face,
    asked: Arc<AtomicUsize>,
}

fn rig(mode: Mode) -> Rig {
    let dir = common::tempdir();
    let store = dir.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    FileStore::create_with_params(&store, &pw, FAST)
        .unwrap()
        .put(
            "proj_db",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
    let safe = dir.path().join("safe");
    std::fs::create_dir(&safe).unwrap();
    let cfg = HostConfig::new(
        "lane-x",
        &["proj_"],
        vec![AllowRoot {
            path: safe.clone(),
            agent_unreadable: true,
        }],
        dir.path().join("ledger.json"),
        dir.path().join("rec.jsonl"),
    )
    .unwrap();
    let opened = store.clone();
    let asked = Arc::new(AtomicUsize::new(0));
    let face = Face::new(
        cfg,
        Box::new(move || {
            let pw = SecretValue::from_string("pw".into());
            let s = FileStore::open_with(&opened, Unlock::Passphrase(&pw))?;
            Ok(match mode {
                Mode::Plain => Box::new(s) as Box<dyn Store>,
                Mode::Broken => Box::new(Broken(s)),
                Mode::Flaky => Box::new(Flaky(s, std::cell::Cell::new(0))),
            })
        }),
        Box::new(Yes(asked.clone())),
    );
    Rig {
        _dir: dir,
        store,
        safe,
        face,
        asked,
    }
}

fn call(f: &Face, tool: &str, path: &Path) -> Value {
    f.call(
        tool,
        &json!({"placements":[{"name":"proj_db","path":path.to_string_lossy()}]}),
    )["placements"][0]
        .clone()
}

fn word(f: &Face, tool: &str, path: &Path) -> String {
    call(f, tool, path)["status"].as_str().unwrap().to_string()
}

#[test]
fn verify_says_in_sync_stale_drifted_and_missing() {
    let r = rig(Mode::Plain);
    let out = r.safe.join("db.secret");
    assert_eq!(word(&r.face, "verify_placement", &out), "missing");
    assert_eq!(word(&r.face, "deliver", &out), "placed");
    assert_eq!(word(&r.face, "verify_placement", &out), "in-sync");

    // The store moves on to a new version: the file is behind it.
    let pw = SecretValue::from_string("pw".into());
    FileStore::open_with(&r.store, Unlock::Passphrase(&pw))
        .unwrap()
        .put(
            "proj_db",
            SecretValue::from_string("CANARY-words-newer".into()),
            BTreeMap::new(),
        )
        .unwrap();
    assert_eq!(word(&r.face, "verify_placement", &out), "stale");

    // Deliver again, then edit the file by hand: it has drifted.
    assert_eq!(word(&r.face, "deliver", &out), "placed");
    assert_eq!(word(&r.face, "verify_placement", &out), "in-sync");
    let mut text = std::fs::read(&out).unwrap();
    text.push(b'!');
    std::fs::write(&out, text).unwrap();
    assert_eq!(word(&r.face, "verify_placement", &out), "drifted");
}

#[test]
fn a_store_that_cannot_be_read_is_a_store_error_not_a_missing_name() {
    let r = rig(Mode::Broken);
    let out = r.safe.join("db.secret");
    let got = call(&r.face, "deliver", &out);
    assert_eq!(got["status"], "store-error");
    assert!(!out.exists(), "nothing was placed");
    // Control: a name the store really lacks is told apart.
    let none = r.face.call(
        "deliver",
        &json!({"placements":[{"name":"proj_nope","path":out.to_string_lossy()}]}),
    );
    assert_ne!(none["placements"][0]["status"], "store-error");
}

#[test]
fn a_refusal_carries_a_fixed_hint_and_a_success_carries_none() {
    let r = rig(Mode::Plain);
    let out = r.safe.join("db.secret");
    // The same file under a path that is not the canonical spelling.
    let upper = PathBuf::from(r.safe.to_string_lossy().to_uppercase()).join("db.secret");
    let refused = call(&r.face, "deliver", &upper);
    if upper != out {
        assert_eq!(refused["status"], "bad-path");
        let hint = refused["hint"].as_str().expect("a refusal has a hint");
        assert!(
            hint.contains("8.3"),
            "the hint names the short-name case: {hint}"
        );
        assert!(!hint.contains(CANARY));
    }
    let placed = call(&r.face, "deliver", &out);
    assert_eq!(placed["status"], "placed");
    assert!(
        placed.get("hint").is_none(),
        "a success has no hint: {placed}"
    );
}

#[test]
fn the_readme_lists_every_status_word() {
    let readme = include_str!("../README.md");
    for w in [
        "in-sync",
        "stale",
        "drifted",
        "version-gone",
        "missing",
        "loose-perms",
        "unreadable",
        "placed",
        "out-of-scope",
        "no-such-name",
        "bad-path",
        "path-not-allowed",
        "denied",
        "timed-out",
        "approval-unavailable",
        "record-failed",
        "not-private",
        "unsupported",
        "store-error",
        "io",
        "bad-request",
    ] {
        assert!(
            readme.contains(&format!("| `{w}` |")),
            "the crate README has no table row for `{w}`"
        );
        if w != "placed" && w != "in-sync" {
            assert!(
                secretant_mcp::hint(w).is_some(),
                "status word `{w}` has no hint"
            );
        }
    }
    assert!(secretant_mcp::hint("placed").is_none());
    assert!(secretant_mcp::hint("in-sync").is_none());
}

#[test]
fn a_placement_that_does_not_check_out_afterwards_removes_a_file_it_created() {
    let r = rig(Mode::Flaky);
    let out = r.safe.join("db.secret");
    let got = call(&r.face, "deliver", &out);
    assert_eq!(got["status"], "not-private");
    assert!(got["version"].is_null(), "no version is reported");
    assert!(!out.exists(), "the file this call created is removed again");
}

#[test]
fn a_placement_that_does_not_check_out_afterwards_never_removes_a_file_that_was_already_there() {
    let r = rig(Mode::Flaky);
    let out = r.safe.join("db.secret");
    std::fs::write(&out, b"was here before").unwrap();
    let got = call(&r.face, "deliver", &out);
    assert_eq!(got["status"], "not-private");
    assert!(out.exists(), "a file that existed before is not deleted");
}

#[cfg(windows)]
#[test]
fn a_name_the_system_cannot_look_up_is_an_io_word_not_a_missing_file() {
    let r = rig(Mode::Plain);
    // `*` is not a legal file name character: the lookup itself fails, which is not "the file is absent".
    let bad = r.safe.join("a*b");
    assert_eq!(word(&r.face, "verify_placement", &bad), "io");
    // Control: a legal name that is simply absent is `missing`.
    assert_eq!(
        word(&r.face, "verify_placement", &r.safe.join("ab")),
        "missing"
    );
}

#[test]
fn a_name_deleted_and_put_again_verifies_as_version_gone() {
    let r = rig(Mode::Plain);
    let out = r.safe.join("db.secret");
    assert_eq!(word(&r.face, "deliver", &out), "placed");
    let pw = SecretValue::from_string("pw".into());
    let mut s = FileStore::open_with(&r.store, Unlock::Passphrase(&pw)).unwrap();
    s.delete("proj_db").unwrap();
    s.put(
        "proj_db",
        SecretValue::from_string("CANARY-words-again".into()),
        BTreeMap::new(),
    )
    .unwrap();
    drop(s);
    let got = call(&r.face, "verify_placement", &out);
    assert_eq!(got["status"], "version-gone");
    let hint = got["hint"].as_str().expect("says what to do");
    assert!(hint.contains("deliver"), "{hint}");
    assert_eq!(word(&r.face, "deliver", &out), "placed");
    assert_eq!(word(&r.face, "verify_placement", &out), "in-sync");
}

#[test]
fn delivering_twice_asks_again_and_answers_the_same() {
    let r = rig(Mode::Plain);
    let out = r.safe.join("db.secret");
    let first = call(&r.face, "deliver", &out);
    let bytes = std::fs::read(&out).unwrap();
    let second = call(&r.face, "deliver", &out);
    assert_eq!(first["status"], "placed");
    assert_eq!(first["version"], 1);
    assert_eq!(second, first);
    assert_eq!(std::fs::read(&out).unwrap(), bytes);
    assert_eq!(r.asked.load(Ordering::SeqCst), 2, "asked each time");
    assert_eq!(word(&r.face, "verify_placement", &out), "in-sync");
}

#[test]
fn a_store_that_cannot_be_opened_fails_the_whole_call_and_places_nothing() {
    let r = rig(Mode::Plain);
    let out = r.safe.join("db.secret");
    std::fs::rename(&r.store, r.store.with_extension("moved")).unwrap();
    let args = json!({"placements":[{"name":"proj_db","path":out.to_string_lossy()}]});
    // Twice: retrying the same call does not help.
    for _ in 0..2 {
        for tool in ["list_names", "verify_placement", "deliver"] {
            assert_eq!(
                r.face.call(tool, &args),
                json!({"error": "store-error"}),
                "{tool}"
            );
        }
        assert!(!out.exists(), "nothing was placed");
    }
}

#[test]
fn answers_have_the_shape_the_readme_shows() {
    let r = rig(Mode::Plain);
    let out = r.safe.join("db.secret");
    let none = json!({"placements": []});
    assert_eq!(r.face.call("verify_placement", &none), none);
    assert_eq!(r.face.call("deliver", &none), none);
    assert_eq!(r.face.call("ledger_read", &json!({})), json!({"rows": []}));
    let missing = call(&r.face, "verify_placement", &out);
    assert_eq!(missing["name"], "proj_db");
    assert_eq!(missing["path"], out.to_string_lossy().as_ref());
    assert_eq!(missing["status"], "missing");
    assert!(missing["version"].is_null());
    assert!(missing["hint"].is_string());
    assert_eq!(word(&r.face, "deliver", &out), "placed");
    let in_sync = call(&r.face, "verify_placement", &out);
    assert!(in_sync["version"].is_null(), "a number only for `placed`");
    assert!(in_sync.get("hint").is_none());
    let rows = r.face.call("ledger_read", &json!({}));
    assert_eq!(rows["rows"][0]["name"], "proj_db");
    assert_eq!(rows["rows"][0]["version"], 1);
    assert!(rows["rows"][0]["target"].is_string());
}

#[test]
fn the_denied_hint_names_hello_only_in_a_build_without_it() {
    let hint = secretant_mcp::hint("denied").unwrap();
    assert!(hint.contains("declined"), "{hint}");
    assert_eq!(hint.contains("`hello`"), !cfg!(feature = "hello"), "{hint}");
}

#[test]
fn a_ledger_and_a_record_that_are_missing_are_created() {
    let r = rig(Mode::Plain);
    let (ledger, record) = (
        r._dir.path().join("ledger.json"),
        r._dir.path().join("rec.jsonl"),
    );
    assert!(!ledger.exists() && !record.exists());
    assert_eq!(
        word(&r.face, "deliver", &r.safe.join("db.secret")),
        "placed"
    );
    assert!(ledger.is_file() && record.is_file());
}
