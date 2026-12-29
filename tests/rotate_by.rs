//! ROADMAP row 15: `SECRETANT_ROTATE_BY_DAYS` makes `doctor` name the entries due for rotation.

use std::path::Path;
use std::process::{Command, Output};

const PASS: &str = "a long passphrase";
const VALUE: &str = "CANARY-rotate-7c1e";

fn cli(store: &Path, days: Option<&str>, args: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(store)
        .arg("--passphrase-env")
        .args(args)
        .env("SECRETANT_PASSPHRASE", PASS)
        .env_remove("SECRETANT_ROTATE_BY_DAYS");
    if let Some(d) = days {
        c.env("SECRETANT_ROTATE_BY_DAYS", d);
    }
    c.output().unwrap()
}

fn made(dir: &tempfile::TempDir) -> std::path::PathBuf {
    let path = dir.path().join("s.secretant");
    let pass = secretant::SecretValue::from_string(PASS.to_string());
    let params = secretant::KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };
    secretant::FileStore::create_with_params(&path, &pass, params).unwrap();
    let mut s = secretant::FileStore::open(&path, &pass).unwrap();
    for name in ["b_name", "a_name"] {
        secretant::Store::put(
            &mut s,
            name,
            secretant::SecretValue::from_string(VALUE.to_string()),
            Default::default(),
        )
        .unwrap();
    }
    path
}

fn due(o: &Output) -> Vec<String> {
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(!out.contains(VALUE));
    out.lines()
        .filter(|l| l.contains("rotate it"))
        .map(str::to_string)
        .collect()
}

#[test]
fn doctor_names_each_entry_that_is_due_and_still_exits_0() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    let o = cli(&path, Some("0"), &["doctor"]);
    assert_eq!(
        due(&o),
        [
            "warn a_name: not changed for 0 days or more; rotate it",
            "warn b_name: not changed for 0 days or more; rotate it",
        ]
    );
    assert_eq!(o.status.code(), Some(0));
}

#[test]
fn doctor_says_nothing_about_rotation_when_nothing_is_due_or_unset() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    for days in [Some("365"), None] {
        let o = cli(&path, days, &["doctor"]);
        assert_eq!(due(&o), Vec::<String>::new(), "{days:?}");
        assert_eq!(o.status.code(), Some(0));
    }
}

#[test]
fn a_value_that_is_not_a_number_of_days_is_wrong_usage() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    for bad in ["soon", "-1", ""] {
        let o = cli(&path, Some(bad), &["doctor"]);
        assert_eq!(o.status.code(), Some(2), "{bad:?}");
    }
}

#[test]
fn header_only_doctor_lists_no_entry_as_due() {
    let dir = tempfile::tempdir().unwrap();
    let path = made(&dir);
    // The control: with no days of grace, a full doctor lists entries.
    assert!(!due(&cli(&path, Some("0"), &["doctor"])).is_empty());
    let o = cli(&path, Some("0"), &["doctor", "--header-only"]);
    assert_eq!(due(&o), Vec::<String>::new());
    assert_eq!(o.status.code(), Some(0));
}
