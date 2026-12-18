// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tamper-evident trail (feature `audit`): every tool call is chained, the chain verifies, and no secret
//! value in any form reaches the trail's files. Positive control: the planted value is found in the delivered
//! file with the same scan that must not find it in the trail.

mod common;

use secretant::{FileStore, KdfParams, SecretValue, Store, Unlock};
use secretant_mcp::audit::AuditTrail;
use secretant_mcp::{AllowRoot, Decision, Face, HostConfig, PlacementApprover, PlacementRequest};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;

const CANARY: &str = "CANARY-audit-5be20d7714ac93f8";
const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

struct Approve;
impl PlacementApprover for Approve {
    fn approve(&self, _: &PlacementRequest) -> Decision {
        Decision::Approved
    }
}

fn forms() -> Vec<Vec<u8>> {
    let b = CANARY.as_bytes();
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let mut v = vec![
        b.to_vec(),
        hex.clone().into_bytes(),
        hex.to_uppercase().into_bytes(),
    ];
    // The distinctive middle, in case of a partial.
    v.push(CANARY.split('-').nth(2).unwrap().as_bytes().to_vec());
    v
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Every file in `dir` whose name starts with `prefix`, as bytes (the SQLite file and any journal or WAL beside it).
fn trail_bytes(dir: &Path, prefix: &str) -> Vec<(String, Vec<u8>)> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().starts_with(prefix))
        .map(|e| {
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect()
}

#[test]
fn calls_are_chained_verify_and_hold_no_value() {
    let dir = common::tempdir();
    let store = dir.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    let mut s = FileStore::create_with_params(&store, &pw, FAST).unwrap();
    s.put(
        "proj_db",
        SecretValue::from_string(CANARY.into()),
        BTreeMap::new(),
    )
    .unwrap();
    let safe = dir.path().join("safe");
    std::fs::create_dir(&safe).unwrap();
    let trail_path = dir.path().join("face-audit.sqlite");

    let cfg = HostConfig::new(
        "lane-x",
        &["proj_"],
        vec![AllowRoot {
            path: safe.clone(),
            agent_unreadable: true,
        }],
        dir.path().join("ledger.json"),
        dir.path().join("face-record.jsonl"),
    )
    .unwrap()
    .with_audit_trail(trail_path.clone());
    let opener_store = store.clone();
    let face = Face::new(
        cfg,
        Box::new(move || {
            let pw = SecretValue::from_string("pw".into());
            FileStore::open_with(&opener_store, Unlock::Passphrase(&pw))
                .map(|s| Box::new(s) as Box<dyn Store>)
        }),
        Box::new(Approve),
    );

    let out = safe.join("db.secret");
    let place = json!({"placements": [{"name": "proj_db", "path": out.to_string_lossy()}]});
    let _: Value = face.call("list_names", &json!({}));
    let _: Value = face.call("verify_placement", &place);
    let v: Value = face.call("deliver", &place);
    assert_eq!(v["placements"][0]["status"], "placed");
    let _: Value = face.call("ledger_read", &json!({}));

    // Positive control: the value really was in play, and the scan finds it where it is.
    let delivered = std::fs::read(&out).unwrap();
    for f in forms().iter().take(1) {
        assert!(
            contains(&delivered, f),
            "the scan must find the planted value in the delivered file"
        );
    }

    // The chain verifies, and the calls are in it (names and tools are kept fields).
    AuditTrail::open(&trail_path).unwrap().verify().unwrap();
    let files = trail_bytes(dir.path(), "face-audit");
    assert!(!files.is_empty(), "the trail file exists");
    let all: Vec<u8> = files.iter().flat_map(|(_, b)| b.clone()).collect();
    for kept in ["deliver", "list_names", "proj_db", "lane-x"] {
        assert!(contains(&all, kept.as_bytes()), "{kept} should be recorded");
    }

    // No form of the value is in any trail file.
    for f in forms() {
        for (name, bytes) in &files {
            assert!(!contains(bytes, &f), "a value form reached {name}");
        }
    }
}

#[test]
fn a_record_changed_in_place_makes_the_chain_fail_to_verify() {
    let dir = common::tempdir();
    let store = dir.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    FileStore::create_with_params(&store, &pw, FAST)
        .unwrap()
        .put(
            "proj_db",
            SecretValue::from_string("v".into()),
            BTreeMap::new(),
        )
        .unwrap();
    let trail_path = dir.path().join("face-audit.sqlite");
    let cfg = HostConfig::new(
        "lane-x",
        &["proj_"],
        vec![AllowRoot {
            path: dir.path().to_path_buf(),
            agent_unreadable: true,
        }],
        dir.path().join("ledger.json"),
        dir.path().join("face-record.jsonl"),
    )
    .unwrap()
    .with_audit_trail(trail_path.clone());
    let face = Face::new(
        cfg,
        Box::new(move || {
            let pw = SecretValue::from_string("pw".into());
            FileStore::open_with(&store, Unlock::Passphrase(&pw))
                .map(|s| Box::new(s) as Box<dyn Store>)
        }),
        Box::new(Approve),
    );
    for _ in 0..3 {
        let _: Value = face.call("list_names", &json!({}));
    }
    drop(face);

    // Control: the untouched chain verifies.
    AuditTrail::open(&trail_path).unwrap().verify().unwrap();

    // Change one recorded word in place, keeping the length, in whichever file holds it.
    let mut changed = 0;
    for (name, mut bytes) in trail_bytes(dir.path(), "face-audit") {
        if let Some(at) = bytes.windows(10).position(|w| w == b"list_names") {
            bytes[at + 9] = b'z';
            std::fs::write(dir.path().join(&name), &bytes).unwrap();
            changed += 1;
        }
    }
    assert_eq!(changed, 1, "exactly one file held the recorded tool name");

    // The file still opens (the damage is in the chain, not the container), and verification refuses it.
    let reopened = AuditTrail::open(&trail_path).expect("the file still opens");
    assert!(
        reopened.verify().is_err(),
        "a record changed in place must fail verification"
    );
}
