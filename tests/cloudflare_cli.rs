// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `secretant cloudflare` command, end to end, against a fake Cloudflare API on localhost.
//! Only in a build with the test-only feature `test-base-url`, which lets the binary be pointed at
//! a localhost address (and nothing else). The canary token and value must reach the fake and no
//! other place: not an output line, not an error.

#![cfg(feature = "test-base-url")]

use secretant::{FileStore, KdfParams, SecretValue, Store};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output, Stdio};
use std::sync::{Arc, Mutex};

const TOKEN: &str = "CANARYtoken-cli-4d1e9a07b3c5";
const VALUE: &str = "CANARY-worker-value-cli-7e2f61";
const PASS: &str = "CANARY-pass-cli-3a9c80";
const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

/// Method, path, head and body of each request the fake saw.
type Log = Arc<Mutex<Vec<(String, String, String, String)>>>;

struct Fake {
    base: String,
    requests: Log,
    names: Arc<Mutex<Vec<String>>>,
}

fn fake() -> Fake {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/client/v4", listener.local_addr().unwrap());
    let requests: Log = Arc::default();
    let names: Arc<Mutex<Vec<String>>> = Arc::default();
    let (seen, set) = (requests.clone(), names.clone());
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            let Ok(mut c) = conn else { continue };
            let mut raw = Vec::new();
            let mut buf = [0u8; 4096];
            let (head_end, len) = loop {
                let n = c.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break (0, 0);
                }
                raw.extend_from_slice(&buf[..n]);
                if let Some(p) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&raw[..p]).to_lowercase();
                    let len = head
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    break (p + 4, len);
                }
            };
            if head_end == 0 {
                continue;
            }
            while raw.len() < head_end + len {
                let n = c.read(&mut buf).unwrap_or(0);
                if n == 0 {
                    break;
                }
                raw.extend_from_slice(&buf[..n]);
            }
            let head = String::from_utf8_lossy(&raw[..head_end]).into_owned();
            let body = String::from_utf8_lossy(&raw[head_end..]).into_owned();
            let mut first = head.lines().next().unwrap_or("").split(' ');
            let (method, path) = (
                first.next().unwrap_or("").to_string(),
                first.next().unwrap_or("").to_string(),
            );
            seen.lock()
                .unwrap()
                .push((method.clone(), path.clone(), head.clone(), body.clone()));
            let (status, reply) = if !head.contains(&format!("Bearer {TOKEN}")) {
                (403, r#"{"success":false,"errors":[]}"#.to_string())
            } else if method == "GET" && path.ends_with("/secrets") {
                let list: Vec<_> = set
                    .lock()
                    .unwrap()
                    .iter()
                    .map(|x| serde_json::json!({"name": x, "type": "secret_text"}))
                    .collect();
                (
                    200,
                    serde_json::json!({"success": true, "result": list}).to_string(),
                )
            } else if method == "PATCH" && path.ends_with("/secrets-bulk") {
                let v: serde_json::Value = serde_json::from_str(&body).unwrap();
                for k in v["secrets"].as_object().unwrap().keys() {
                    let mut g = set.lock().unwrap();
                    if !g.contains(k) {
                        g.push(k.clone());
                    }
                }
                (200, r#"{"success":true,"result":{}}"#.to_string())
            } else {
                (404, "{}".to_string())
            };
            let out = format!(
                "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            );
            let _ = c.write_all(out.as_bytes());
        }
    });
    Fake {
        base,
        requests,
        names,
    }
}

struct Rig {
    dir: tempfile::TempDir,
    manifest: String,
}

fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let pw = SecretValue::from_string(PASS.into());
    let mut store =
        FileStore::create_with_params(dir.path().join("s.secretant"), &pw, FAST).unwrap();
    for (n, v) in [("cf_token", TOKEN), ("db", VALUE)] {
        store
            .put(n, SecretValue::from_string(v.into()), BTreeMap::new())
            .unwrap();
    }
    let manifest = dir.path().join("cf.json");
    std::fs::write(
        &manifest,
        serde_json::json!({
            "account_id": "acct123",
            "script": "humboldt",
            "token": "cf_token",
            "secrets": [{"name": "db", "var": "DB_URL"}]
        })
        .to_string(),
    )
    .unwrap();
    Rig {
        manifest: manifest.to_str().unwrap().to_string(),
        dir,
    }
}

impl Rig {
    fn run(&self, base: Option<&str>, mode: &str) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
        c.arg("--store")
            .arg(self.dir.path().join("s.secretant"))
            .arg("--passphrase-env")
            .args(["cloudflare", mode, &self.manifest])
            .env("SECRETANT_PASSPHRASE", PASS)
            .env_remove("SECRETANT_TEST_CF_BASE_URL")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(b) = base {
            c.env("SECRETANT_TEST_CF_BASE_URL", b);
        }
        c.output().unwrap()
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn no_canary(o: &Output) {
    for s in [text(&o.stdout), text(&o.stderr)] {
        assert!(
            !s.contains(TOKEN) && !s.contains(VALUE) && !s.contains(PASS),
            "{s}"
        );
    }
}

#[test]
fn plan_apply_and_verify_run_end_to_end_with_exact_lines_and_no_canary() {
    let f = fake();
    let r = rig();

    let plan = r.run(Some(&f.base), "plan");
    assert_eq!(plan.status.code(), Some(0), "{}", text(&plan.stderr));
    assert_eq!(text(&plan.stdout), "db create\n");
    no_canary(&plan);
    assert!(f.names.lock().unwrap().is_empty(), "plan sends no value");

    let verify = r.run(Some(&f.base), "verify");
    assert_eq!(verify.status.code(), Some(1));
    assert_eq!(text(&verify.stdout), "db unset\n");

    let apply = r.run(Some(&f.base), "apply");
    assert_eq!(apply.status.code(), Some(0), "{}", text(&apply.stderr));
    assert_eq!(text(&apply.stdout), "sent 1 secret(s)\n");
    no_canary(&apply);
    assert_eq!(*f.names.lock().unwrap(), ["DB_URL"]);
    // The value reached the fake once, in a write, and nowhere else.
    let sent = f.requests.lock().unwrap();
    let writes: Vec<_> = sent.iter().filter(|q| q.0 == "PATCH").collect();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].3.contains(VALUE));
    assert!(
        sent.iter()
            .all(|q| q.2.contains(&format!("Bearer {TOKEN}")))
    );
    drop(sent);

    let verify = r.run(Some(&f.base), "verify");
    assert_eq!(verify.status.code(), Some(0));
    assert_eq!(text(&verify.stdout), "db set\n");
    no_canary(&verify);

    let again = r.run(Some(&f.base), "plan");
    assert_eq!(text(&again.stdout), "db unchanged\n");
}

#[test]
fn a_refused_token_is_one_fixed_sentence_and_exit_1() {
    let f = fake();
    let r = rig();
    // A wrong token in the store: the fake answers 403.
    let pw = SecretValue::from_string(PASS.into());
    let mut s = FileStore::open_with(
        r.dir.path().join("s.secretant"),
        secretant::Unlock::Passphrase(&pw),
    )
    .unwrap();
    s.put(
        "cf_token",
        SecretValue::from_string("CANARY-wrong-token".into()),
        BTreeMap::new(),
    )
    .unwrap();
    let o = r.run(Some(&f.base), "plan");
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(
        text(&o.stderr).trim(),
        "secretant: Cloudflare refused the token"
    );
    assert!(!text(&o.stderr).contains("CANARY-wrong-token"));
    no_canary(&o);
}

#[test]
fn an_address_that_is_not_localhost_is_refused_and_nothing_is_sent() {
    let f = fake();
    let r = rig();
    let port = f
        .base
        .rsplit(':')
        .next()
        .unwrap()
        .split('/')
        .next()
        .unwrap()
        .to_string();
    for bad in [
        "http://example.com/client/v4".to_string(),
        format!("http://127.0.0.1.evil.example:{port}/client/v4"),
        format!("http://127.0.0.1@evil.example:{port}/client/v4"),
        format!("https://127.0.0.1:{port}/client/v4"),
    ] {
        let o = r.run(Some(&bad), "apply");
        assert_eq!(o.status.code(), Some(1), "{bad}");
        assert_eq!(
            text(&o.stderr).trim(),
            "secretant: the test API address must be http on localhost; nothing was sent",
            "{bad}"
        );
        no_canary(&o);
    }
    assert!(
        f.requests.lock().unwrap().is_empty(),
        "no request may leave when the address is refused"
    );
}

/// A closed localhost port: if a changed manifest still reads, the command fails to connect here
/// and never reaches the real API.
const DEAD_API: &str = "http://127.0.0.1:9/client/v4";

#[test]
fn a_manifest_cut_short_anywhere_is_refused_with_exit_1_and_names_the_manifest() {
    let r = rig();
    let good = std::fs::read(&r.manifest).unwrap();
    // Every proper prefix of this one-line object is invalid JSON.
    for cut in (0..good.len()).step_by(7) {
        std::fs::write(&r.manifest, &good[..cut]).unwrap();
        let o = r.run(Some(DEAD_API), "plan");
        assert_eq!(o.status.code(), Some(1), "cut at {cut}");
        assert!(text(&o.stderr).contains("manifest"), "cut at {cut}");
        no_canary(&o);
    }
}

#[test]
fn a_manifest_with_one_byte_changed_is_refused_or_planned_and_prints_no_canary() {
    let r = rig();
    let good = std::fs::read(&r.manifest).unwrap();
    for i in (0..good.len()).step_by(5) {
        let mut b = good.clone();
        b[i] ^= 0x01;
        std::fs::write(&r.manifest, &b).unwrap();
        let o = r.run(Some(DEAD_API), "plan");
        assert!(
            matches!(o.status.code(), Some(0) | Some(1)),
            "byte {i}: {:?}",
            o.status.code()
        );
        no_canary(&o);
    }
}
