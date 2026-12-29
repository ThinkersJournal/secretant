// SPDX-License-Identifier: MIT OR Apache-2.0
//! The no-value test at the rmcp layer (pm-ants condition): the real MCP server
//! is driven with raw JSON-RPC lines, well formed and malformed, and every byte
//! it writes back (and every log line) must be free of the canary in any form.
#![cfg(feature = "stdio")]

mod common;

use secretant::{FileStore, KdfParams, SecretValue, Store, Unlock};
use secretant_mcp::serve::FaceServer;
use secretant_mcp::{AllowRoot, Decision, Face, HostConfig, PlacementApprover, PlacementRequest};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader, duplex};

const CANARY: &str = "CANARY-wire-5c2e90ab17d4f386";
/// Text the CLIENT types into malformed calls. It is not a stored value.
const TYPED: &str = "TYPED-wire-0a1b2c3d4e5f";
/// Only stops a hung server from hanging the run. No pass depends on how fast a reply comes.
const HANG: Duration = Duration::from_secs(60);

struct Yes;
impl PlacementApprover for Yes {
    fn approve(&self, _: &PlacementRequest) -> Decision {
        Decision::Approved
    }
}

fn forms() -> Vec<String> {
    let b = CANARY.as_bytes();
    let hex: String = b.iter().map(|x| format!("{x:02x}")).collect();
    vec![
        CANARY.to_string(),
        hex.clone(),
        hex.to_uppercase(),
        "5c2e90ab17d4f386".to_string(),
    ]
}

#[tokio::test]
async fn nothing_the_server_writes_names_a_value() {
    let dir = common::tempdir();
    let store = dir.path().join("s.secretant");
    let pw = SecretValue::from_string("pw".into());
    FileStore::create_with_params(
        &store,
        &pw,
        KdfParams {
            m_kib: 8,
            t: 1,
            p: 1,
        },
    )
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
    let st = store.clone();
    let face = Face::new(
        cfg,
        Box::new(move || {
            let pw = SecretValue::from_string("pw".into());
            FileStore::open_with(&st, Unlock::Passphrase(&pw))
                .map(|s| Box::new(s) as Box<dyn Store>)
        }),
        Box::new(Yes),
    );

    let (client, server) = duplex(1 << 16);
    tokio::spawn(async move {
        use rmcp::ServiceExt;
        if let Ok(svc) = FaceServer::new(face).serve(server).await {
            let _ = svc.waiting().await;
        }
    });
    let (r, mut w) = tokio::io::split(client);
    let mut r = BufReader::new(r);
    let mut heard = String::new();
    macro_rules! exchange {
        ($line:expr) => {{
            say($line, &mut w).await;
            let mut got = String::new();
            tokio::time::timeout(HANG, r.read_line(&mut got))
                .await
                .expect("the server did not reply")
                .unwrap();
            heard.push_str(&got);
            serde_json::from_str::<Value>(&got).unwrap_or(Value::Null)
        }};
    }

    let init = exchange!(
        json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"t","version":"0"}}})
        .to_string()
    );
    assert!(init["result"].is_object());
    say(
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}).to_string(),
        &mut w,
    )
    .await;

    let list =
        exchange!(json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}).to_string());
    let names: Vec<_> = list["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        ["list_names", "ledger_read", "verify_placement", "deliver"],
        "only these four tools exist"
    );

    let out = safe.join("db.secret");
    let call = |id: u32, name: &str, args: Value| {
        json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}}).to_string()
    };
    let ok = exchange!(call(
        3,
        "deliver",
        json!({"placements":[{"name":"proj_db","path":out.to_string_lossy()}]})
    ));
    assert_eq!(ok["result"]["isError"], false);
    assert_eq!(
        std::fs::read_to_string(&out).unwrap(),
        CANARY,
        "the canary was in play"
    );
    exchange!(call(4, "list_names", json!({})));
    exchange!(call(5, "get", json!({"name":"proj_db","note":TYPED})));
    exchange!(call(6, "deliver", json!({"placements": TYPED})));
    exchange!(call(
        7,
        "deliver",
        json!({"placements":[{"name":TYPED,"path":7}]})
    ));
    // Malformed at the protocol layer: arguments that name a value must not be echoed.
    exchange!(json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":{"x":TYPED},"arguments":TYPED}}).to_string());
    exchange!(json!({"jsonrpc":"2.0","id":9,"method":TYPED,"params":{"v":TYPED}}).to_string());
    exchange!(json!({"jsonrpc":"2.0","id":10,"method":"tools/call","params":TYPED}).to_string());
    // A cut-off line gets no reply. Send it, close our side and read all the server still has to say,
    // so that nothing it writes can go unchecked.
    say(
        format!("{{\"jsonrpc\":\"2.0\",\"id\":11,\"method\":\"{TYPED}"),
        &mut w,
    )
    .await;
    w.shutdown().await.unwrap();
    tokio::time::timeout(HANG, r.read_to_string(&mut heard))
        .await
        .expect("the server did not close")
        .unwrap();

    assert!(heard.len() > 200, "the server answered");
    assert_value_not_echoed(&heard);
}

/// The STORED value must never come back, in any form, on any path. Text the
/// client typed (`TYPED`) is not a stored value; rmcp itself repeats an unknown
/// method name in its "method not found" error, and that is the only place it
/// may appear (the shim cannot change rmcp's own protocol errors).
fn assert_value_not_echoed(heard: &str) {
    for f in forms() {
        assert!(!heard.contains(&f), "{f:?} came back over the wire");
    }
    for l in heard.lines().filter(|l| l.contains(TYPED)) {
        assert!(
            client_echo_is_allowed(l),
            "client text echoed outside rmcp's own protocol errors: {l}"
        );
    }
}

async fn say(text: String, w: &mut tokio::io::WriteHalf<tokio::io::DuplexStream>) {
    w.write_all(format!("{text}\n").as_bytes()).await.unwrap();
}

/// The only places the client's own typed text may come back: rmcp's "method not found" (-32601, which
/// repeats the method name) and rmcp's "invalid parameters" (-32602) when a parameter does not parse, whose
/// `data.detail` quotes the offending text after "invalid type:". Both are the client's own words returned
/// to it, not a stored value (the `forms()` check above rules those out on every line, whatever the code).
fn client_echo_is_allowed(line: &str) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return false;
    };
    let err = &v["error"];
    match err["code"].as_i64() {
        Some(-32601) => true,
        Some(-32602) => {
            err["data"]["detail"]
                .as_str()
                .is_some_and(|d| d.starts_with("invalid type:") && d.contains(TYPED))
                && !err["message"].as_str().unwrap_or("").contains(TYPED)
        }
        _ => false,
    }
}

fn error_line(code: i64, message: &str, detail: &str) -> String {
    json!({"jsonrpc":"2.0","id":1,"error":{"code":code,"message":message,"data":{"detail":detail}}})
        .to_string()
}

#[test]
fn the_allowance_for_echoed_client_text_is_only_what_rmcp_does() {
    let quoted = format!("invalid type: string \"{TYPED}\", expected a map");
    // What rmcp really sends is allowed.
    assert!(client_echo_is_allowed(&error_line(
        -32602,
        "invalid parameters for tools/call",
        &quoted
    )));
    assert!(client_echo_is_allowed(&error_line(
        -32601,
        &format!("method not found: {TYPED}"),
        ""
    )));
    // Anything else is refused: another code, the text in the message, a detail that is not a type error,
    // a line that is not an error at all.
    for line in [
        error_line(-32603, "internal error", &quoted),
        error_line(-32602, &format!("bad {TYPED}"), &quoted),
        error_line(-32602, "invalid parameters", &format!("note {TYPED}")),
        json!({"jsonrpc":"2.0","id":1,"result":{"text":TYPED}}).to_string(),
        format!("log line {TYPED}"),
    ] {
        assert!(!client_echo_is_allowed(&line), "{line}");
    }
}

#[test]
#[should_panic(expected = "came back over the wire")]
fn a_stored_value_in_an_invalid_parameters_error_still_fails_the_test() {
    let quoted = format!("invalid type: string \"{TYPED}\", expected a map");
    let heard = error_line(-32602, "invalid parameters for tools/call", &quoted)
        + "\n"
        + &error_line(
            -32602,
            "invalid parameters",
            &format!("invalid type: {CANARY}"),
        );
    assert_value_not_echoed(&heard);
}

#[test]
#[should_panic(expected = "came back over the wire")]
fn a_stored_value_in_a_method_not_found_error_still_fails_the_test() {
    let heard = error_line(-32601, &format!("method not found: {CANARY}"), "");
    assert_value_not_echoed(&heard);
}
