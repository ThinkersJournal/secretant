// SPDX-License-Identifier: MIT OR Apache-2.0
//! README sentences added after a reader round: what an export bundle keeps after `retire`, the
//! answer for a dropped version, and what a dry-run `import` counts for a deleted name.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

const PASS: &str = "a long passphrase";

fn cli(store: &Path, args: &[&str], input: &str) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(store)
        .arg("--passphrase-env")
        .args(args)
        .env("SECRETANT_PASSPHRASE", PASS)
        .env("SECRETANT_RETIRE_AFTER_DAYS", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn ok(store: &Path, args: &[&str], input: &str) -> String {
    let o = cli(store, args, input);
    assert_eq!(o.status.code(), Some(0), "{args:?}: {o:?}");
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn a_bundle_made_earlier_still_holds_a_retired_version_and_the_store_says_no_such_entry() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("s.json");
    let bundle = dir.path().join("bundle.json");
    ok(&store, &["init"], "");
    ok(&store, &["put", "K"], "old");
    ok(&store, &["rotate", "K"], "new");
    let export = [
        "export",
        bundle.to_str().unwrap(),
        "--bundle-passphrase-stdin",
    ];
    ok(&store, &export, &format!("{PASS}\n"));
    ok(&store, &["retire", "K", "--apply"], "");

    let gone = cli(&store, &["get", "K", "--version", "1"], "");
    assert_eq!(gone.status.code(), Some(1));
    let said = String::from_utf8_lossy(&gone.stderr);
    assert!(said.contains("no such entry"), "{said}");
    assert_eq!(ok(&store, &["get", "K"], ""), "new");
    assert_eq!(ok(&bundle, &["get", "K", "--version", "1"], ""), "old");
}

#[test]
fn a_dry_run_counts_the_bundles_versions_and_a_deleted_name_comes_back_as_one() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("s.json");
    let bundle = dir.path().join("bundle.json");
    ok(&store, &["init"], "");
    ok(&store, &["put", "K"], "old");
    ok(&store, &["rotate", "K"], "new");
    let b = bundle.to_str().unwrap();
    let pass = format!("{PASS}\n");
    ok(&store, &["export", b, "--bundle-passphrase-stdin"], &pass);
    ok(&store, &["delete", "K", "--confirm", "K"], "");

    let import = ["import", b, "--bundle-passphrase-stdin"];
    let dry = ok(&store, &import, &pass);
    assert!(dry.contains("new    K (2 versions)"), "{dry}");
    let mut apply = import.to_vec();
    apply.push("--apply");
    ok(&store, &apply, &pass);
    assert_eq!(ok(&store, &["get", "K", "--version", "3"], ""), "new");
    for v in ["1", "2"] {
        let o = cli(&store, &["get", "K", "--version", v], "");
        assert_eq!(o.status.code(), Some(1), "version {v}");
    }
}
