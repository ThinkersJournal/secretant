// SPDX-License-Identifier: MIT OR Apache-2.0
//! The host binary: bad invocations fail closed, and a real stdio session lists
//! only the four tools and answers `list_names`, with no value on the wire.
#![cfg(feature = "stdio")]

mod common;

#[cfg(windows)]
use secretant::{FileStore, KdfParams, SecretValue, Store};
use serde_json::json;
#[cfg(windows)]
use std::collections::BTreeMap;
#[cfg(windows)]
use std::io::{BufRead, BufReader, Write};
use std::process::Command;
#[cfg(windows)]
use std::process::Stdio;

const BIN: &str = env!("CARGO_BIN_EXE_secretant-mcp");
#[cfg(windows)]
const CANARY: &str = "CANARY-bin-8d0f4a2b6c19";

#[test]
fn bad_invocations_fail_closed() {
    assert_eq!(Command::new(BIN).status().unwrap().code(), Some(2));
    assert_eq!(
        Command::new(BIN)
            .args(["--passphrase", "x"])
            .status()
            .unwrap()
            .code(),
        Some(2)
    );
    let d = common::tempdir();
    let cfg = d.path().join("h.json");
    // An unknown field (say a passphrase) is refused, not ignored.
    std::fs::write(&cfg, json!({"role":"r","prefixes":["p_"],"store":"s","ledger":"l","record":"r","roots":[],"passphrase":"x"}).to_string()).unwrap();
    assert_eq!(
        Command::new(BIN)
            .arg("--config")
            .arg(&cfg)
            .status()
            .unwrap()
            .code(),
        Some(1)
    );
    // No prefixes: no scope, no server.
    std::fs::write(
        &cfg,
        json!({"role":"r","prefixes":[],"store":"s","ledger":"l","record":"r","roots":[]})
            .to_string(),
    )
    .unwrap();
    assert_eq!(
        Command::new(BIN)
            .arg("--config")
            .arg(&cfg)
            .status()
            .unwrap()
            .code(),
        Some(1)
    );
}

#[cfg(windows)]
#[test]
fn a_real_session_over_stdio() {
    let d = common::tempdir();
    let store = d.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    let mut s = FileStore::create_with_params(
        &store,
        &pw,
        KdfParams {
            m_kib: 8,
            t: 1,
            p: 1,
        },
    )
    .unwrap();
    s.add_os_wrap().unwrap();
    s.put(
        "proj_db",
        SecretValue::from_string(CANARY.into()),
        BTreeMap::new(),
    )
    .unwrap();
    s.put(
        "zzz_hidden",
        SecretValue::from_string(CANARY.into()),
        BTreeMap::new(),
    )
    .unwrap();
    let cfg = d.path().join("h.json");
    std::fs::write(
        &cfg,
        json!({"role":"r","prefixes":["proj_"],"store":store,"ledger":d.path().join("l.json"),
        "record":d.path().join("rec.jsonl"),"roots":[]})
        .to_string(),
    )
    .unwrap();
    let mut child = Command::new(BIN)
        .arg("--config")
        .arg(&cfg)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut heard = String::new();
    let mut ask = |v: serde_json::Value, expect_reply: bool| {
        writeln!(stdin, "{v}").unwrap();
        if expect_reply {
            let mut l = String::new();
            out.read_line(&mut l).unwrap();
            heard.push_str(&l);
            l
        } else {
            String::new()
        }
    };
    let init = ask(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
        true,
    );
    let init: serde_json::Value = serde_json::from_str(&init).unwrap();
    assert_eq!(
        init["result"]["serverInfo"],
        json!({"name":"secretant-mcp","version":env!("CARGO_PKG_VERSION")})
    );
    ask(
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        false,
    );
    let list = ask(
        json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"list_names","arguments":{}}}),
        true,
    );
    assert!(
        list.contains("proj_db") && !list.contains("zzz_hidden"),
        "{list}"
    );
    let del = ask(
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"deliver","arguments":{"placements":[{"name":"proj_db","path":"C:/nowhere/x"}]}}}),
        true,
    );
    assert!(del.contains("isError"), "{del}");
    assert!(!heard.contains(CANARY));
    drop(stdin);
    let _ = child.wait();
}

/// Without the `hello` feature the binary has no way to ask a person, so it must refuse every delivery
/// itself, even for a path that is allowed and a name that is in scope.
#[cfg(all(windows, not(feature = "hello")))]
#[test]
fn a_build_without_hello_denies_every_delivery() {
    let d = common::tempdir();
    let store = d.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    let mut s = FileStore::create_with_params(
        &store,
        &pw,
        KdfParams {
            m_kib: 8,
            t: 1,
            p: 1,
        },
    )
    .unwrap();
    s.add_os_wrap().unwrap();
    s.put(
        "proj_db",
        SecretValue::from_string(CANARY.into()),
        BTreeMap::new(),
    )
    .unwrap();
    let safe = d.path().join("safe");
    std::fs::create_dir(&safe).unwrap();
    let target = safe.join("db.secret");
    let cfg = d.path().join("h.json");
    std::fs::write(
        &cfg,
        json!({"role":"r","prefixes":["proj_"],"store":store,"ledger":d.path().join("l.json"),
        "record":d.path().join("rec.jsonl"),"roots":[{"path":safe,"agent_unreadable":true}]})
        .to_string(),
    )
    .unwrap();
    let mut child = Command::new(BIN)
        .arg("--config")
        .arg(&cfg)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut ask = |v: serde_json::Value, expect_reply: bool| {
        writeln!(stdin, "{v}").unwrap();
        let mut l = String::new();
        if expect_reply {
            out.read_line(&mut l).unwrap();
        }
        l
    };
    ask(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}}),
        true,
    );
    ask(
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        false,
    );
    let del = ask(
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"deliver","arguments":{"placements":[{"name":"proj_db","path":target.to_string_lossy()}]}}}),
        true,
    );
    drop(stdin);
    let _ = child.wait();
    assert!(del.contains("denied"), "{del}");
    assert!(!target.exists(), "nothing was placed");
    assert!(!del.contains(CANARY));
}

/// The config names a store that does not exist, so a config that still reads stops at the store
/// and the server never starts.
const HOST: &str = r#"{"role":"r","prefixes":["p_"],"store":"no-such-store","ledger":"l.json","record":"rec.jsonl","roots":[]}"#;

fn exit_code_with_config(bytes: &[u8]) -> (Option<i32>, String) {
    let d = common::tempdir();
    let cfg = d.path().join("h.json");
    std::fs::write(&cfg, bytes).unwrap();
    let o = Command::new(BIN)
        .arg("--config")
        .arg(&cfg)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn a_host_config_cut_short_anywhere_is_refused_with_exit_1_and_says_it_is_not_valid() {
    for cut in (0..HOST.len()).step_by(6) {
        let (code, err) = exit_code_with_config(&HOST.as_bytes()[..cut]);
        assert_eq!(code, Some(1), "cut at {cut}");
        assert!(
            err.contains("the config file is not valid"),
            "cut at {cut}: {err}"
        );
    }
}

#[test]
fn a_host_config_with_one_byte_changed_exits_1_without_starting() {
    for i in (0..HOST.len()).step_by(4) {
        let mut b = HOST.as_bytes().to_vec();
        b[i] ^= 0x01;
        let (code, _) = exit_code_with_config(&b);
        assert_eq!(code, Some(1), "byte {i}");
    }
}

/// README: which keys of `host.json` are required.
#[test]
fn a_host_config_needs_every_key_but_a_roots_agent_unreadable() {
    let whole: serde_json::Value = serde_json::from_str(HOST).unwrap();
    for key in whole.as_object().unwrap().keys() {
        let mut less = whole.clone();
        less.as_object_mut().unwrap().remove(key);
        let (code, err) = exit_code_with_config(less.to_string().as_bytes());
        assert_eq!(code, Some(1), "without {key}");
        assert!(
            err.contains("the config file is not valid"),
            "without {key}: {err}"
        );
    }
    // A root needs `path`; `agent_unreadable` may be left out, and the config is then read (the
    // server gets as far as the store, which this config does not have).
    for (root, says) in [
        (
            serde_json::json!({"agent_unreadable": true}),
            "the config file is not valid",
        ),
        (
            serde_json::json!({"path": "r"}),
            "the store could not be opened",
        ),
    ] {
        let mut with = whole.clone();
        with["roots"] = serde_json::json!([root]);
        let (code, err) = exit_code_with_config(with.to_string().as_bytes());
        assert_eq!(code, Some(1), "{root}");
        assert!(err.contains(says), "{root}: {err}");
    }
}

/// README: the server is a workspace member and is not on crates.io.
#[test]
fn this_crate_is_marked_as_never_published() {
    let manifest = include_str!("../Cargo.toml");
    assert!(manifest.lines().any(|l| l.trim() == "publish = false"));
}
