// SPDX-License-Identifier: MIT OR Apache-2.0
//! README: `SECRETANT_DELIVERY_TARGETS` and `SECRETANT_EGRESS_ALLOW` belong to the command; the
//! library calls do not read them. Each test runs itself again with the variable set, so no test
//! changes the environment of a running process.

use std::process::Command;

const CHILD: &str = "SECRETANT_TEST_CHILD";

/// True in the child. In the parent, runs `test` again with `var=value` and checks that it passed.
fn in_child(test: &str, var: &str, value: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        assert_eq!(std::env::var(var).as_deref(), Ok(value));
        return true;
    }
    let o = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact"])
        .env(CHILD, "1")
        .env(var, value)
        .output()
        .unwrap();
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(o.status.success() && out.contains("1 passed"), "{out}");
    false
}

#[test]
fn library_delivery_does_not_read_delivery_targets() {
    // Set but empty: the command would allow no directory at all.
    if !in_child(
        "library_delivery_does_not_read_delivery_targets",
        "SECRETANT_DELIVERY_TARGETS",
        "no-such-directory",
    ) {
        return;
    }
    use secretant::{FileStore, KdfParams, Ledger, Placement, SecretValue, Store, Target};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.json");
    let pass = SecretValue::from_string("pw".into());
    let fast = KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };
    let mut store = FileStore::create_with_params(&path, &pass, fast).unwrap();
    store
        .put(
            "A",
            SecretValue::from_string("one".into()),
            Default::default(),
        )
        .unwrap();
    let out = dir.path().join("out");
    let placements = [Placement {
        name: "A".into(),
        target: Target::File(out.clone()),
    }];
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    secretant::apply(&store, &mut ledger, &placements);
    assert_eq!(std::fs::read(&out).unwrap(), b"one");
}

#[cfg(feature = "test-base-url")]
#[test]
fn library_cloudflare_calls_do_not_read_egress_allow() {
    if !in_child(
        "library_cloudflare_calls_do_not_read_egress_allow",
        "SECRETANT_EGRESS_ALLOW",
        "example.com",
    ) {
        return;
    }
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/client/v4", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut c, _) = listener.accept().unwrap();
        let mut got = Vec::new();
        let mut buf = [0u8; 1024];
        while !got.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = c.read(&mut buf).unwrap();
            assert!(n > 0);
            got.extend_from_slice(&buf[..n]);
        }
        let body = r#"{"success":true,"result":[{"name":"A"}]}"#;
        write!(
            c,
            "HTTP/1.1 200 X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
        .unwrap();
    });
    let worker = secretant::CloudflareWorker::new("a1", "w").with_base_url(base);
    let token = secretant::SecretValue::from_string("t0ken".into());
    assert_eq!(worker.list(&token).unwrap(), ["A"]);
    server.join().unwrap();
}
