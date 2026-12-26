//! ROADMAP row 19: `SECRETANT_EGRESS_ALLOW` lists the hosts `secretant cloudflare` may call. No test
//! here reaches the network: each stops before the store is opened or because there is no store.

#![cfg(feature = "cloudflare")]

use std::process::{Command, Output};

fn plan(allow: Option<&str>, mode: &str) -> Output {
    let dir = tempfile::tempdir().unwrap();
    let manifest = dir.path().join("m.json");
    std::fs::write(
        &manifest,
        r#"{"account_id":"a1","script":"w","token":"T","secrets":[{"name":"n","var":"V"}]}"#,
    )
    .unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(dir.path().join("none.json"))
        .args(["--passphrase-env", "cloudflare", mode])
        .arg(&manifest)
        .env("SECRETANT_PASSPHRASE", "a long passphrase")
        .env_remove("SECRETANT_EGRESS_ALLOW")
        .env_remove("SECRETANT_TEST_CF_BASE_URL");
    if let Some(a) = allow {
        c.env("SECRETANT_EGRESS_ALLOW", a);
    }
    c.output().unwrap()
}

fn said(o: &Output) -> String {
    assert_eq!(o.status.code(), Some(1));
    String::from_utf8_lossy(&o.stderr).into_owned()
}

#[test]
fn a_host_that_is_not_listed_is_refused_before_the_store_is_opened() {
    for allow in [
        "example.com",
        "",
        "cloudflare.com",
        "api.cloudflare.com.evil.example",
    ] {
        for mode in ["plan", "apply", "verify"] {
            let err = said(&plan(Some(allow), mode));
            assert!(
                err.contains("SECRETANT_EGRESS_ALLOW"),
                "{allow:?} {mode}: {err}"
            );
        }
    }
}

#[test]
fn a_listed_host_or_an_unset_setting_goes_on_to_the_store() {
    for allow in [
        None,
        Some("api.cloudflare.com"),
        Some("example.com, API.Cloudflare.com"),
    ] {
        let err = said(&plan(allow, "plan"));
        assert!(err.contains("no store at that path"), "{allow:?}: {err}");
    }
}
