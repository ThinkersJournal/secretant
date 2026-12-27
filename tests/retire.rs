// SPDX-License-Identifier: MIT OR Apache-2.0
//! ROADMAP row 18: old versions are dropped only by `retire NAME --apply`.
//! `SECRETANT_RETIRE_AFTER_DAYS` gives the age; on its own it never deletes anything.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PASS: &str = "a long passphrase";
const ENV: &str = "SECRETANT_RETIRE_AFTER_DAYS";

fn cli(store: &Path, days: Option<&str>, args: &[&str], input: &str) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(store)
        .arg("--passphrase-env")
        .args(args)
        .env("SECRETANT_PASSPHRASE", PASS)
        .env_remove(ENV)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(d) = days {
        c.env(ENV, d);
    }
    let mut child = c.spawn().unwrap();
    // A command that refuses before reading may have closed its end already.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

/// A store whose entry `n` has versions 1, 2 and 3 holding `v1`, `v2` and `v3`.
fn made(dir: &tempfile::TempDir) -> PathBuf {
    let path = dir.path().join("s.secretant");
    let pass = secretant::SecretValue::from_string(PASS.to_string());
    let params = secretant::KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };
    secretant::FileStore::create_with_params(&path, &pass, params).unwrap();
    let mut s = secretant::FileStore::open(&path, &pass).unwrap();
    for v in ["v1", "v2", "v3"] {
        let value = secretant::SecretValue::from_string(v.to_string());
        secretant::Store::put(&mut s, "n", value, Default::default()).unwrap();
    }
    path
}

/// The versions of `n` that can still be read, asked of the command itself.
fn kept(store: &Path) -> Vec<u32> {
    (1..=4)
        .filter(|v| {
            let v = v.to_string();
            let o = cli(store, None, &["get", "n", "--version", &v], "");
            o.status.success()
        })
        .collect()
}

fn out(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn without_apply_retire_only_says_which_versions_would_go() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let o = cli(&path, Some("0"), &["retire", "n"], "");
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert_eq!(
        out(&o),
        "would retire n version 1\nwould retire n version 2\n"
    );
    assert_eq!(kept(&path), [1, 2, 3]);
}

#[test]
fn apply_drops_the_old_versions_keeps_the_latest_and_numbering_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let o = cli(&path, Some("0"), &["retire", "n", "--apply"], "");
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert_eq!(out(&o), "retired n version 1\nretired n version 2\n");
    assert_eq!(kept(&path), [3]);
    assert_eq!(out(&cli(&path, None, &["get", "n"], "")), "v3");
    assert_eq!(out(&cli(&path, None, &["put", "n"], "v4")), "version 4\n");
}

#[test]
fn a_version_replaced_more_recently_than_the_age_stays() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let o = cli(&path, Some("365"), &["retire", "n", "--apply"], "");
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert_eq!(out(&o), "");
    assert_eq!(kept(&path), [1, 2, 3]);
}

#[test]
fn retire_without_the_setting_or_for_a_missing_name_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let o = cli(&path, None, &["retire", "n", "--apply"], "");
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert!(String::from_utf8_lossy(&o.stderr).contains(ENV));
    let o = cli(&path, Some("0"), &["retire", "gone", "--apply"], "");
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    let o = cli(&path, Some("soon"), &["retire", "n", "--apply"], "");
    assert_eq!(o.status.code(), Some(2), "{o:?}");
    assert_eq!(kept(&path), [1, 2, 3]);
}

#[test]
fn the_setting_alone_never_deletes_on_put_rotate_get_or_doctor() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    for args in [["rotate", "n"], ["put", "n"], ["get", "n"]] {
        let o = cli(&path, Some("0"), &args, "v");
        assert_eq!(o.status.code(), Some(0), "{args:?} {o:?}");
    }
    assert_eq!(
        cli(&path, Some("0"), &["doctor"], "").status.code(),
        Some(0)
    );
    assert_eq!(kept(&path), [1, 2, 3, 4]);
}

#[test]
fn doctor_counts_the_versions_that_can_be_retired_and_still_exits_0() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let line = "warn n: 2 old version(s) can be retired";
    let o = cli(&path, Some("0"), &["doctor"], "");
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(out(&o).lines().any(|l| l == line), "{}", out(&o));
    for (days, args) in [
        (None, &["doctor"][..]),
        (Some("365"), &["doctor"][..]),
        (Some("0"), &["doctor", "--header-only"][..]),
    ] {
        let o = cli(&path, days, args, "");
        assert!(!out(&o).contains("retired"), "{days:?} {args:?}");
    }
}

#[test]
fn the_dropped_values_stay_in_prev_until_the_next_change_and_in_an_earlier_backup() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let backup = dir.path().join("backup.json");
    let prev = dir.path().join("s.secretant.prev");
    let ok = |store: &Path, days: Option<&str>, args: &[&str], input: &str| {
        let o = cli(store, days, args, input);
        assert_eq!(o.status.code(), Some(0), "{args:?}: {o:?}");
        o
    };
    ok(&path, None, &["backup", backup.to_str().unwrap()], "");
    ok(&path, Some("0"), &["retire", "n", "--apply"], "");
    assert_eq!(kept(&path), [3]);

    let copy = dir.path().join("copy.json");
    std::fs::copy(&prev, &copy).unwrap();
    for held in [&copy, &backup] {
        let o = ok(held, None, &["get", "n", "--version", "1"], "");
        assert_eq!(out(&o), "v1");
    }

    ok(&path, None, &["put", "other"], "x");
    std::fs::copy(&prev, &copy).unwrap();
    assert_eq!(kept(&copy), [3], "the next change overwrote the copy");
    assert_eq!(
        kept(&backup),
        [1, 2, 3],
        "the earlier backup still has them"
    );
}
