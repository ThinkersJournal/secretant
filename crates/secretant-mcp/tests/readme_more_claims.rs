// SPDX-License-Identifier: MIT OR Apache-2.0
//! README sentences about the agent face listed as untested in `docs/CLAIMS.md`.

mod common;

use secretant::{FileStore, KdfParams, SecretValue, Store, Unlock};
use secretant_mcp::{AllowRoot, Decision, Face, HostConfig, PlacementApprover, PlacementRequest};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

struct Approve;
impl PlacementApprover for Approve {
    fn approve(&self, _: &PlacementRequest) -> Decision {
        Decision::Approved
    }
}

/// A store holding `proj_db`, an allowed folder, and a face over both.
fn rig(dir: &tempfile::TempDir, shape: impl FnOnce(HostConfig) -> HostConfig) -> (Face, PathBuf) {
    rig_with(dir, Box::new(Approve), shape)
}

fn rig_with(
    dir: &tempfile::TempDir,
    approver: Box<dyn PlacementApprover>,
    shape: impl FnOnce(HostConfig) -> HostConfig,
) -> (Face, PathBuf) {
    let store = dir.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    let cheap = KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };
    let safe = dir.path().join("safe");
    if !store.exists() {
        FileStore::create_with_params(&store, &pw, cheap)
            .unwrap()
            .put(
                "proj_db",
                SecretValue::from_string("CANARY-more-19c4".into()),
                BTreeMap::new(),
            )
            .unwrap();
        std::fs::create_dir(&safe).unwrap();
    }
    let cfg = HostConfig::new(
        "lane-x",
        &["proj_"],
        vec![AllowRoot {
            path: safe.clone(),
            agent_unreadable: true,
        }],
        dir.path().join("ledger.json"),
        dir.path().join("record.jsonl"),
    )
    .unwrap();
    let face = Face::new(
        shape(cfg),
        Box::new(move || {
            let pw = SecretValue::from_string("pw".into());
            FileStore::open_with(&store, Unlock::Passphrase(&pw))
                .map(|s| Box::new(s) as Box<dyn Store>)
        }),
        approver,
    );
    (face, safe.join("db.secret"))
}

#[test]
fn verify_says_unreadable_for_a_name_the_store_lacks() {
    let dir = common::tempdir();
    let (face, out) = rig(&dir, |c| c);
    let verify = |name: &str| {
        let args = json!({"placements":[{"name":name,"path":out.to_string_lossy()}]});
        face.call("verify_placement", &args)["placements"][0].clone()
    };
    assert_eq!(verify("proj_db")["status"], "missing", "control");
    let got = verify("proj_nope");
    assert_eq!(got["status"], "unreadable");
    assert!(got["hint"].is_string());
}

#[cfg(feature = "audit")]
#[test]
fn a_failed_trail_append_fails_the_call_and_the_plain_record_is_still_written() {
    let dir = common::tempdir();
    let trail = dir.path().join("trail.sqlite");
    let (good, _) = rig(&dir, |c| c.with_audit_trail(trail));
    assert_eq!(good.call("list_names", &json!({}))["names"][0], "proj_db");

    // A directory where the trail file should be: no append can succeed.
    let blocked = dir.path().to_path_buf();
    let (bad, out) = rig(&dir, |c| c.with_audit_trail(blocked));
    let args = json!({"placements":[{"name":"proj_db","path":out.to_string_lossy()}]});
    let record = dir.path().join("record.jsonl");
    let before = std::fs::read_to_string(&record).unwrap().lines().count();
    for tool in ["list_names", "deliver"] {
        assert_eq!(
            bad.call(tool, &args),
            json!({"error": "record-failed"}),
            "{tool}"
        );
    }
    assert!(!out.exists(), "nothing was placed");
    let after = std::fs::read_to_string(&record).unwrap().lines().count();
    assert!(after > before, "the plain record is written all the same");
}

struct Answer(Decision);
impl PlacementApprover for Answer {
    fn approve(&self, _: &PlacementRequest) -> Decision {
        self.0
    }
}

#[test]
fn each_refusal_of_the_approver_has_its_own_word() {
    for (decision, word) in [
        (Decision::Denied, "denied"),
        (Decision::TimedOut, "timed-out"),
        (Decision::Unavailable, "approval-unavailable"),
    ] {
        let dir = common::tempdir();
        let (face, out) = rig_with(&dir, Box::new(Answer(decision)), |c| c);
        let args = json!({"placements":[{"name":"proj_db","path":out.to_string_lossy()}]});
        let got = face.call("deliver", &args)["placements"][0].clone();
        assert_eq!(got["status"], word);
        assert!(got["hint"].is_string());
        assert!(!out.exists(), "{word}: nothing was placed");
    }
}

#[cfg(feature = "stdio")]
#[test]
fn the_server_exits_at_start_on_a_store_it_cannot_open() {
    let dir = common::tempdir();
    // `rig` makes a store with a passphrase only: no operating-system wrap.
    let _ = rig(&dir, |c| c);
    for store in ["none.secretant", "s.secretant"] {
        let host = json!({
            "role": "lane-x", "prefixes": ["proj_"], "roots": [],
            "store": dir.path().join(store),
            "ledger": dir.path().join("ledger.json"),
            "record": dir.path().join("record.jsonl"),
        });
        let cfg = dir.path().join("host.json");
        std::fs::write(&cfg, host.to_string()).unwrap();
        let o = std::process::Command::new(env!("CARGO_BIN_EXE_secretant-mcp"))
            .arg("--config")
            .arg(&cfg)
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(1), "{store}");
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("the store could not be opened"),
            "{store}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
}
