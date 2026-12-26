//! ROADMAP row 16, restrict-only: `SECRETANT_KEYWRAP_METHODS` lists the ways a new store may be
//! opened. `init` refuses a wrap that is not listed and never adds one because it is listed.

use secretant::FileStore;
use std::path::Path;
use std::process::{Command, Output};

fn init(store: &Path, methods: Option<&str>, flags: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(store)
        .args(["--passphrase-env", "init"])
        .args(flags)
        .env("SECRETANT_PASSPHRASE", "a long passphrase")
        .env_remove("SECRETANT_KEYWRAP_METHODS");
    if let Some(m) = methods {
        c.env("SECRETANT_KEYWRAP_METHODS", m);
    }
    c.output().unwrap()
}

fn kinds(store: &Path) -> Vec<String> {
    let mut k: Vec<String> = FileStore::inspect(store)
        .unwrap()
        .wraps
        .into_iter()
        .map(|w| w.0)
        .collect();
    k.sort();
    k
}

fn refused(o: &Output, store: &Path) {
    assert_eq!(o.status.code(), Some(1));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("SECRETANT_KEYWRAP_METHODS"), "{err}");
    assert!(o.stdout.is_empty(), "no recovery key");
    assert!(!store.exists(), "nothing was created");
}

#[test]
fn a_recovery_key_or_os_wrap_that_is_not_listed_is_refused_and_nothing_is_created() {
    let dir = tempfile::tempdir().unwrap();
    for (n, flag) in ["--recovery", "--add-os"].iter().enumerate() {
        let store = dir.path().join(format!("{n}.json"));
        refused(&init(&store, Some("passphrase"), &[flag]), &store);
    }
}

#[test]
fn a_list_without_passphrase_refuses_init_which_always_makes_that_wrap() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("s.json");
    refused(&init(&store, Some("os,recovery"), &[]), &store);
}

#[test]
fn a_listed_method_is_allowed() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("s.json");
    let o = init(&store, Some("passphrase, recovery"), &["--recovery"]);
    assert_eq!(o.status.code(), Some(0));
    assert_eq!(kinds(&store).len(), 2);
}

#[test]
fn listing_a_method_never_adds_it() {
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain.json");
    assert_eq!(init(&plain, None, &[]).status.code(), Some(0));
    let listed = dir.path().join("listed.json");
    let o = init(&listed, Some("passphrase,recovery,os"), &[]);
    assert_eq!(o.status.code(), Some(0));
    assert!(o.stdout.is_empty(), "no recovery key");
    assert_eq!(kinds(&listed), kinds(&plain));
    assert_eq!(kinds(&listed).len(), 1);
}

#[test]
fn a_name_that_is_not_a_method_is_wrong_usage() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("s.json");
    for bad in ["", "passphrase,", "password", "passphrase;os"] {
        let o = init(&store, Some(bad), &[]);
        assert_eq!(o.status.code(), Some(2), "{bad:?}");
        assert!(!store.exists());
    }
}
