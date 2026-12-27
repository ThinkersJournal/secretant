// SPDX-License-Identifier: MIT OR Apache-2.0
//! ROADMAP row 17: `SECRETANT_DELIVERY_TARGETS` limits the directories `deliver` may write in. It
//! names no target, so it can refuse a write and never redirect one.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const PASS: &str = "a long passphrase";
const VALUE: &str = "CANARY-targets-93ab";

struct Rig {
    dir: tempfile::TempDir,
    inside: PathBuf,
    outside: PathBuf,
}

fn rig() -> Rig {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.secretant");
    let pass = secretant::SecretValue::from_string(PASS.to_string());
    let params = secretant::KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };
    secretant::FileStore::create_with_params(&path, &pass, params).unwrap();
    let mut s = secretant::FileStore::open(&path, &pass).unwrap();
    secretant::Store::put(
        &mut s,
        "n",
        secretant::SecretValue::from_string(VALUE.to_string()),
        Default::default(),
    )
    .unwrap();
    let inside = dir.path().join("inside");
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(inside.join("sub")).unwrap();
    std::fs::create_dir(&outside).unwrap();
    Rig {
        dir,
        inside,
        outside,
    }
}

fn deliver(r: &Rig, allow: Option<OsString>, mode: &str, targets: &[&Path]) -> Output {
    let placements: Vec<String> = targets
        .iter()
        .map(|t| {
            let file = t.to_str().unwrap().replace('\\', "/");
            format!(r#"{{"name":"n","file":"{file}"}}"#)
        })
        .collect();
    let manifest = r.dir.path().join("m.json");
    let body = format!(r#"{{"placements":[{}]}}"#, placements.join(","));
    std::fs::write(&manifest, body).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(r.dir.path().join("s.secretant"))
        .args(["--passphrase-env", "deliver", mode])
        .arg(&manifest)
        .env("SECRETANT_PASSPHRASE", PASS)
        .env_remove("SECRETANT_DELIVERY_TARGETS");
    if let Some(a) = allow {
        c.env("SECRETANT_DELIVERY_TARGETS", a);
    }
    c.output().unwrap()
}

fn only(dirs: &[&Path]) -> Option<OsString> {
    Some(std::env::join_paths(dirs).unwrap())
}

fn refused(o: &Output) {
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    let said = String::from_utf8_lossy(&o.stderr);
    assert!(said.contains("SECRETANT_DELIVERY_TARGETS"), "{said}");
    assert!(!said.contains(VALUE));
}

#[test]
fn a_write_outside_the_listed_directories_is_refused_and_nothing_at_all_is_written() {
    let r = rig();
    let good = r.inside.join("good");
    let bad = r.outside.join("bad");
    for mode in ["plan", "apply"] {
        refused(&deliver(&r, only(&[&r.inside]), mode, &[&good, &bad]));
    }
    assert!(!good.exists() && !bad.exists());
}

#[test]
fn a_path_that_climbs_out_of_a_listed_directory_is_refused() {
    let r = rig();
    let climbing = r.inside.join("..").join("outside").join("bad");
    refused(&deliver(&r, only(&[&r.inside]), "apply", &[&climbing]));
    assert!(!r.outside.join("bad").exists());
}

#[test]
fn a_set_but_empty_list_allows_no_directory() {
    let r = rig();
    let t = r.inside.join("t");
    refused(&deliver(&r, Some(OsString::new()), "apply", &[&t]));
    assert!(!t.exists());
}

#[test]
fn listed_directories_and_those_below_them_are_written_and_unset_limits_nothing() {
    let r = rig();
    let a = r.inside.join("a");
    let below = r.inside.join("sub").join("b");
    let both = only(&[&r.dir.path().join("no-such-dir"), &r.inside]);
    let o = deliver(&r, both, "apply", &[&a, &below]);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert_eq!(std::fs::read_to_string(&a).unwrap(), VALUE);
    assert_eq!(std::fs::read_to_string(&below).unwrap(), VALUE);
    let free = r.outside.join("free");
    let o = deliver(&r, None, "apply", &[&free]);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(free.exists());
}

#[test]
fn verify_writes_nothing_so_the_setting_does_not_limit_it() {
    let r = rig();
    let t = r.outside.join("t");
    assert_eq!(deliver(&r, None, "apply", &[&t]).status.code(), Some(0));
    let o = deliver(&r, only(&[&r.inside]), "verify", &[&t]);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
}

/// A target given as a bare file name is in the directory the command runs in.
#[test]
fn a_bare_file_name_is_judged_by_the_directory_the_command_runs_in() {
    let r = rig();
    let manifest = r.dir.path().join("m.json");
    std::fs::write(&manifest, r#"{"placements":[{"name":"n","file":"bare"}]}"#).unwrap();
    let apply = |cwd: &Path| {
        Command::new(env!("CARGO_BIN_EXE_secretant"))
            .current_dir(cwd)
            .arg("--store")
            .arg(r.dir.path().join("s.secretant"))
            .args(["--passphrase-env", "deliver", "apply"])
            .arg(&manifest)
            .env("SECRETANT_PASSPHRASE", PASS)
            .env("SECRETANT_DELIVERY_TARGETS", &r.inside)
            .output()
            .unwrap()
    };
    refused(&apply(&r.outside));
    assert!(!r.outside.join("bare").exists());
    let o = apply(&r.inside);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert_eq!(
        std::fs::read_to_string(r.inside.join("bare")).unwrap(),
        VALUE
    );
}
