// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sentences of the rustdoc and the `--help` texts that no other test held.

// `cargo test --all-features` runs everything; the `cloudflare` module needs that feature.
use secretant::installer::{
    InstallError, StoreApplied, apply_store, confirm_recovery, discard_pending, pending_path,
    plan_store, probe_store,
};
use secretant::place_step::{apply_place, plan_place};
use secretant::secrets_step::{
    SecretRequest, SecretsError, Source, apply_secrets, plan_secrets, probe_secrets,
};
use secretant::{
    Action, DeliverError, FileStore, ImportConflict, KdfParams, Ledger, Placement, ReadConfig,
    ReadError, ReadUnlock, SecretReader, SecretValue, State, Store, StoreError, Target, apply,
    plan, verify,
};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Duration;

const PASS: &str = "CANARY-pass-rustdoc-4c1e";
const VALUE: &str = "CANARY-value-rustdoc-9a02";
const FAST: KdfParams = KdfParams {
    m_kib: 8,
    t: 1,
    p: 1,
};

fn sv(s: &str) -> SecretValue {
    SecretValue::from_string(s.to_string())
}

fn sib(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    s.into()
}

fn made(dir: &tempfile::TempDir) -> (PathBuf, FileStore) {
    let path = dir.path().join("s.secretant");
    let mut s = FileStore::create_with_params(&path, &sv(PASS), FAST).unwrap();
    s.put("a", sv(VALUE), BTreeMap::new()).unwrap();
    (path, s)
}

fn file(name: &str, path: PathBuf) -> Placement {
    Placement {
        name: name.into(),
        target: Target::File(path),
    }
}

/// Let every user read `path`.
fn loosen(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o644)).unwrap();
    }
    #[cfg(windows)]
    {
        let o = Command::new("icacls")
            .arg(path)
            .args(["/grant", "*S-1-1-0:R"])
            .output()
            .unwrap();
        assert!(o.status.success(), "icacls could not loosen the file");
    }
}

/// `installer`, `secrets_step`, `place_step`: "never prints or logs". Looks for the words below in the
/// module files `lib.rs` declares, up to each file's first test module.
#[test]
fn the_library_never_prints_or_logs() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let lib = fs::read_to_string(src.join("lib.rs")).unwrap();
    let modules: Vec<&str> = lib
        .lines()
        .map(str::trim)
        .map(|l| l.strip_prefix("pub ").unwrap_or(l))
        .filter_map(|l| l.strip_prefix("mod ")?.strip_suffix(';'))
        .collect();
    assert!(
        modules.len() >= 9,
        "control: the modules are found: {modules:?}"
    );
    for name in modules.iter().copied().chain(["lib"]) {
        let text = fs::read_to_string(src.join(format!("{name}.rs"))).unwrap();
        for (i, line) in text.lines().enumerate() {
            if line.starts_with("#[cfg(test)]") {
                break;
            }
            let line = line.trim_start();
            if line.starts_with("//") {
                continue;
            }
            for word in [
                "print!",
                "println!",
                "dbg!",
                "log::",
                "tracing::",
                "stdout(",
                "stderr(",
            ] {
                // `.stdout(Stdio::…)` sets up a child process's pipes; it writes nothing.
                if line.contains(word) && !line.contains("(Stdio::") {
                    panic!("src/{name}.rs:{}: {word}", i + 1);
                }
            }
        }
    }
}

#[test]
fn a_ledger_that_cannot_be_written_fails_the_placement_after_the_target_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let (_, s) = made(&dir);
    let out = dir.path().join("out");
    let ledger_path = dir.path().join("l.json");
    fs::create_dir(sib(&ledger_path, ".tmp")).unwrap();
    let mut ledger = Ledger::open(&ledger_path).unwrap();
    let ps = [file("a", out.clone())];
    assert_eq!(apply(&s, &mut ledger, &ps)[0].result, Err(DeliverError::Io));
    assert!(
        fs::read(&out).unwrap() == VALUE.as_bytes(),
        "the target was already written when the ledger failed"
    );
    assert!(ledger.entries().is_empty(), "nothing was recorded");
}

#[test]
fn a_failed_ledger_write_keeps_the_version_recorded_before() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut s) = made(&dir);
    let ledger_path = dir.path().join("l.json");
    let mut ledger = Ledger::open(&ledger_path).unwrap();
    let ps = [file("a", dir.path().join("out"))];
    assert!(apply(&s, &mut ledger, &ps)[0].result.is_ok());
    let before = ledger.entries();
    s.put("a", sv("two"), BTreeMap::new()).unwrap();
    fs::create_dir(sib(&ledger_path, ".tmp")).unwrap();
    assert_eq!(apply(&s, &mut ledger, &ps)[0].result, Err(DeliverError::Io));
    assert_eq!(ledger.entries(), before);
}

#[test]
fn a_target_holding_an_earlier_placement_than_the_last_is_drifted() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut s) = made(&dir);
    let out = dir.path().join("out");
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    let ps = [file("a", out.clone())];
    assert_eq!(apply(&s, &mut ledger, &ps)[0].result, Ok(1));
    let first = fs::read(&out).unwrap();
    s.put("a", sv("two"), BTreeMap::new()).unwrap();
    assert_eq!(apply(&s, &mut ledger, &ps)[0].result, Ok(2));
    s.put("a", sv("three"), BTreeMap::new()).unwrap();
    // The ledger's last placement (2) is what is stale; version 1, put back by hand, is drift.
    assert_eq!(verify(&s, &ledger, &ps), vec![(0, State::Stale)]);
    fs::write(&out, first).unwrap();
    assert_eq!(verify(&s, &ledger, &ps), vec![(0, State::Drifted)]);
}

#[test]
fn a_value_that_is_not_one_line_of_text_is_refused_for_an_env_file() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut s) = made(&dir);
    let env = dir.path().join("app.env");
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    let ps = [Placement {
        name: "a".into(),
        target: Target::EnvFile {
            path: env.clone(),
            var: "V".into(),
        },
    }];
    for bad in [&b"x\xff"[..], b"x\0y", b"x\ry", b"x\ny"] {
        s.put("a", SecretValue::new(bad.to_vec()), BTreeMap::new())
            .unwrap();
        assert_eq!(
            apply(&s, &mut ledger, &ps)[0].result,
            Err(DeliverError::Unsupported),
            "{bad:?}"
        );
        assert!(!env.exists(), "{bad:?}");
    }
}

#[test]
fn the_ledger_entries_describe_targets_as_file_and_env() {
    let dir = tempfile::tempdir().unwrap();
    let (_, s) = made(&dir);
    let (out, env) = (dir.path().join("out"), dir.path().join("app.env"));
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    let ps = [
        file("a", out.clone()),
        Placement {
            name: "a".into(),
            target: Target::EnvFile {
                path: env.clone(),
                var: "V".into(),
            },
        },
    ];
    assert!(apply(&s, &mut ledger, &ps).iter().all(|o| o.result.is_ok()));
    assert_eq!(
        ledger.entries(),
        vec![
            ("a".into(), format!("file:{}", out.display()), 1),
            ("a".into(), format!("env:{}#V", env.display()), 1),
        ]
    );
}

#[test]
fn plan_says_update_for_a_right_value_that_others_can_read() {
    let dir = tempfile::tempdir().unwrap();
    let (_, s) = made(&dir);
    let out = dir.path().join("out");
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    let ps = [file("a", out.clone())];
    assert!(apply(&s, &mut ledger, &ps)[0].result.is_ok());
    assert_eq!(plan(&s, &ledger, &ps), vec![(0, Action::Unchanged)]);
    loosen(&out);
    assert_eq!(plan(&s, &ledger, &ps), vec![(0, Action::Update)]);
}

#[test]
fn apply_place_does_not_touch_a_file_that_needs_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (_, s) = made(&dir);
    let out = dir.path().join("out");
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    let first = plan_place(&s, &ledger, vec![file("a", out.clone())]);
    apply_place(&s, &mut ledger, &first).unwrap();
    let old = std::time::UNIX_EPOCH + Duration::from_secs(1_000_000_000);
    fs::File::options()
        .write(true)
        .open(&out)
        .unwrap()
        .set_modified(old)
        .unwrap();
    let again = plan_place(&s, &ledger, vec![file("a", out.clone())]);
    assert_eq!(apply_place(&s, &mut ledger, &again).unwrap().unchanged, 1);
    assert_eq!(fs::metadata(&out).unwrap().modified().unwrap(), old);
}

#[test]
fn a_new_version_that_changes_no_state_does_not_make_a_place_plan_stale() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut s) = made(&dir);
    let out = dir.path().join("out");
    let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
    let plan = plan_place(&s, &ledger, vec![file("a", out.clone())]);
    s.put("a", sv("two"), BTreeMap::new()).unwrap();
    // The target was missing and is still missing: the plan goes ahead with the latest value.
    assert_eq!(apply_place(&s, &mut ledger, &plan).unwrap().placed, 1);
    assert_eq!(fs::read(&out).unwrap(), b"two");
}

fn pending(path: &Path) -> (secretant::installer::PendingStore, SecretValue) {
    let plan = plan_store(path, probe_store(path), false);
    match apply_store(&plan, &sv(PASS)).unwrap() {
        StoreApplied::Pending {
            store,
            recovery_key,
        } => (store, recovery_key),
        _ => panic!("expected a pending store"),
    }
}

#[test]
fn confirm_recovery_never_replaces_a_store_that_appeared_meanwhile() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.json");
    let (store, key) = pending(&path);
    FileStore::create_with_params(&path, &sv("theirs"), FAST).unwrap();
    let before = fs::read(&path).unwrap();
    assert_eq!(
        confirm_recovery(&store, &key).err(),
        Some(InstallError::Exists)
    );
    assert_eq!(fs::read(&path).unwrap(), before);
    assert!(pending_path(&path).exists());
}

#[test]
fn discard_pending_removes_the_pending_previous_generation_too() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.json");
    let _unfinished = pending(&path);
    let prev = sib(&pending_path(&path), ".prev");
    assert!(prev.exists(), "control: there is one to remove");
    discard_pending(&path).unwrap();
    assert!(!prev.exists());
    assert!(!pending_path(&path).exists());
}

#[test]
fn the_default_key_derivation_cost_is_64_mib_three_passes_one_lane() {
    let want = KdfParams {
        m_kib: 64 * 1024,
        t: 3,
        p: 1,
    };
    assert_eq!(KdfParams::default(), want);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.secretant");
    FileStore::create(&path, &sv(PASS)).unwrap();
    assert_eq!(FileStore::inspect(&path).unwrap().wraps[0].1, Some(want));
}

#[test]
fn a_second_passphrase_wrap_has_the_default_cost_and_its_own_salt() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut s) = made(&dir);
    s.add_passphrase_wrap(&sv("second holder")).unwrap();
    let wraps = FileStore::inspect(&path).unwrap().wraps;
    assert_eq!(wraps[1].1, Some(KdfParams::default()));
    let json: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let salt = |i: usize| json["wraps"][i]["salt"].as_str().unwrap().to_string();
    assert_eq!(salt(1).len(), 32);
    assert_ne!(salt(0), salt(1));
}

#[test]
fn metadata_is_shown_by_describe_and_is_not_readable_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut s) = made(&dir);
    let meta = BTreeMap::from([("CANARYmetakey".to_string(), "CANARYmetavalue".to_string())]);
    s.put("a", sv("two"), meta.clone()).unwrap();
    assert_eq!(s.describe("a").unwrap().metadata, meta);
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("ciphertext"), "control: the file is read");
    assert!(!text.contains("CANARYmeta"));
    assert!(!text.contains("43414e4152596d657461"), "nor in hex");
}

#[test]
fn export_needs_an_empty_bundle_and_import_keeps_times_and_metadata() {
    let dir = tempfile::tempdir().unwrap();
    let (_, mut s) = made(&dir);
    let meta = BTreeMap::from([("k".to_string(), "m".to_string())]);
    s.put("a", sv("two"), meta).unwrap();

    let full_path = dir.path().join("full");
    let mut full = FileStore::create_with_params(&full_path, &sv("b"), FAST).unwrap();
    full.put("other", sv("x"), BTreeMap::new()).unwrap();
    let before = fs::read(&full_path).unwrap();
    assert_eq!(s.export_to(&mut full), Err(StoreError::AlreadyExists));
    assert_eq!(fs::read(&full_path).unwrap(), before);

    let mut bundle =
        FileStore::create_with_params(dir.path().join("bundle"), &sv("b"), FAST).unwrap();
    s.export_to(&mut bundle).unwrap();
    // Cross a second boundary, so a time taken at import would differ from the stored one.
    std::thread::sleep(Duration::from_millis(1100));
    let mut target =
        FileStore::create_with_params(dir.path().join("target"), &sv("t"), FAST).unwrap();
    target
        .apply_import(&bundle, ImportConflict::Refuse)
        .unwrap();
    for v in [1, 2] {
        assert_eq!(
            target.version_info("a", v).unwrap(),
            s.version_info("a", v).unwrap()
        );
    }
}

#[test]
fn an_altered_wrapped_key_reads_as_a_wrong_passphrase_and_format_99_as_unsupported() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = made(&dir);
    let good: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut bad = good.clone();
    let wrapped = good["wraps"][0]["wrapped"].as_str().unwrap();
    let first = if wrapped.starts_with('0') { "1" } else { "0" };
    bad["wraps"][0]["wrapped"] = format!("{first}{}", &wrapped[1..]).into();
    fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert_eq!(
        FileStore::open(&path, &sv(PASS)).err(),
        Some(StoreError::WrongPassphrase)
    );

    let mut newer = good;
    newer["format"] = 99.into();
    fs::write(&path, serde_json::to_vec(&newer).unwrap()).unwrap();
    assert_eq!(
        FileStore::inspect(&path).err(),
        Some(StoreError::UnsupportedFormat)
    );
    let config = ReadConfig {
        path,
        unlock: ReadUnlock::Passphrase(sv(PASS)),
        timeout: Duration::from_secs(30),
    };
    assert_eq!(
        SecretReader::open(config).err(),
        Some(ReadError::Unreachable)
    );
}

#[test]
fn apply_secrets_that_cannot_write_leaves_the_store_as_it_was() {
    let dir = tempfile::tempdir().unwrap();
    let (path, mut s) = made(&dir);
    let request = |name: &str, rotate| SecretRequest {
        name: name.into(),
        source: Source::Given(sv("new")),
        rotate,
    };
    let plan = plan_secrets(
        probe_secrets(&s),
        vec![request("a", true), request("b", false)],
    )
    .unwrap();
    let before = fs::read(&path).unwrap();
    fs::create_dir(sib(&path, ".tmp")).unwrap();
    assert_eq!(apply_secrets(&mut s, plan).err(), Some(SecretsError::Io));
    assert_eq!(fs::read(&path).unwrap(), before);
    // The handle did not keep any of it in memory either.
    assert_eq!(s.list(), ["a"]);
    assert_eq!(s.describe("a").unwrap().latest, 1);
}

#[test]
fn doctor_fails_a_store_file_that_others_can_read() {
    let dir = tempfile::tempdir().unwrap();
    let (path, _) = made(&dir);
    let owner = |path: &Path| {
        secretant::doctor(path, None)
            .into_iter()
            .find(|f| f.check == secretant::Check::OwnerOnly)
            .unwrap()
            .level
    };
    assert_eq!(owner(&path), secretant::Level::Info, "control");
    loosen(&path);
    assert_eq!(owner(&path), secretant::Level::Fail);
}

fn cli(env_store: Option<&Path>, env_pass: &str, args: &[&str], stdin: &str) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.args(args)
        .env("SECRETANT_PASSPHRASE", env_pass)
        .env_remove("SECRETANT_STORE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(p) = env_store {
        c.env("SECRETANT_STORE", p);
    }
    let mut child = c.spawn().unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    child.wait_with_output().unwrap()
}

#[test]
fn the_store_flag_beats_secretant_store_which_is_used_without_it() {
    let dir = tempfile::tempdir().unwrap();
    let (flag, var) = (dir.path().join("flag.json"), dir.path().join("var.json"));
    for (path, name) in [(&flag, "FROM_FLAG"), (&var, "FROM_VARIABLE")] {
        FileStore::create_with_params(path, &sv(PASS), FAST)
            .unwrap()
            .put(name, sv("v"), BTreeMap::new())
            .unwrap();
    }
    let listed = |args: &[&str]| {
        let mut all = args.to_vec();
        all.extend(["--passphrase-env", "list"]);
        let o = cli(Some(&var), PASS, &all, "");
        String::from_utf8_lossy(&o.stdout).trim().to_string()
    };
    assert_eq!(listed(&["--store", flag.to_str().unwrap()]), "FROM_FLAG");
    assert_eq!(listed(&[]), "FROM_VARIABLE");
}

#[test]
fn of_several_unlock_options_the_first_in_the_documented_order_is_used() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.json");
    let key = {
        let mut s = FileStore::create_with_params(&path, &sv(PASS), FAST).unwrap();
        s.put("A", sv("v"), BTreeMap::new()).unwrap();
        String::from_utf8(s.add_recovery_wrap().unwrap().expose().to_vec()).unwrap()
    };
    let list = |flags: &[&str], env_pass: &str, stdin: &str| {
        let mut all = vec!["--store", path.to_str().unwrap()];
        all.extend_from_slice(flags);
        all.push("list");
        cli(None, env_pass, &all, stdin).status.code()
    };
    // --passphrase-stdin over --recovery-stdin: the line is read as a passphrase.
    let both = ["--recovery-stdin", "--passphrase-stdin"];
    assert_eq!(list(&both, "wrong", &format!("{PASS}\n")), Some(0));
    // --recovery-stdin over --os (there is no OS wrap, so --os would fail).
    let both = ["--os", "--recovery-stdin"];
    assert_eq!(list(&both, "wrong", &format!("{key}\n")), Some(0));
    // --os over --passphrase-env: the good passphrase in the variable is not used.
    assert_eq!(list(&["--passphrase-env", "--os"], PASS, ""), Some(1));
    // --passphrase-stdin over --passphrase-env.
    let both = ["--passphrase-env", "--passphrase-stdin"];
    assert_eq!(list(&both, "wrong", &format!("{PASS}\n")), Some(0));
    // Control: the variable alone opens it.
    assert_eq!(list(&["--passphrase-env"], PASS, ""), Some(0));
}

/// The Windows wrap needs no feature; the others are tested on real stores by CI's key store jobs.
#[cfg(windows)]
#[test]
fn init_add_os_makes_a_wrap_that_the_os_flag_opens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("s.json");
    let p = path.to_str().unwrap();
    let init = ["--store", p, "--passphrase-env", "init", "--add-os"];
    assert!(cli(None, PASS, &init, "").status.success());
    assert_eq!(
        FileStore::inspect(&path)
            .unwrap()
            .wraps
            .iter()
            .map(|(k, _)| k.clone())
            .collect::<Vec<_>>(),
        ["passphrase", "os-dpapi"]
    );
    let o = cli(None, "not used", &["--store", p, "--os", "list"], "");
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
}

#[cfg(feature = "cloudflare")]
mod cloudflare {
    use super::*;
    use secretant::{CloudflareError, CloudflareWorker, cf};
    use std::io::Read;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    const TOKEN: &str = "CANARYtoken-rustdoc-51ab";

    /// A Worker with no secrets that accepts every write, `delay` after each request.
    fn fake(delay: Duration) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/client/v4", listener.local_addr().unwrap());
        let heads: Arc<Mutex<Vec<String>>> = Arc::default();
        let seen = heads.clone();
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut c) = conn else { continue };
                let mut raw = Vec::new();
                let mut buf = [0u8; 4096];
                // Head, then as many bytes as it announces.
                loop {
                    let n = c.read(&mut buf).unwrap_or(0);
                    raw.extend_from_slice(&buf[..n]);
                    let text = String::from_utf8_lossy(&raw).to_lowercase();
                    let Some(end) = text.find("\r\n\r\n") else {
                        if n == 0 {
                            break;
                        }
                        continue;
                    };
                    let len = text[..end]
                        .lines()
                        .find_map(|l| l.strip_prefix("content-length:"))
                        .and_then(|v| v.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    if n == 0 || raw.len() >= end + 4 + len {
                        seen.lock().unwrap().push(text[..end].to_string());
                        break;
                    }
                }
                std::thread::sleep(delay);
                let body = r#"{"success":true,"result":[]}"#;
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = c.write_all(reply.as_bytes());
            }
        });
        (base, heads)
    }

    fn store(dir: &tempfile::TempDir) -> FileStore {
        let (_, mut s) = made(dir);
        s.put("cf_token", sv(TOKEN), BTreeMap::new()).unwrap();
        s
    }

    fn maps() -> Vec<cf::Mapping> {
        vec![("a".into(), "A".into())]
    }

    #[test]
    fn a_refused_write_records_nothing_in_the_ledger() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(&dir);
        // `A` is already set and every write is refused: only the ledger can tell current from stale.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/client/v4", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut c) = conn else { continue };
                let mut buf = [0u8; 8192];
                let n = c.read(&mut buf).unwrap_or(0);
                let (status, body) = if buf[..n].starts_with(b"GET") {
                    ("200 OK", r#"{"success":true,"result":[{"name":"A"}]}"#)
                } else {
                    ("403 Forbidden", "{}")
                };
                let reply = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = c.write_all(reply.as_bytes());
            }
        });
        let w = CloudflareWorker::new("a", "s").with_base_url(base);
        let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
        assert_eq!(
            cf::apply(&s, &mut ledger, &w, "cf_token", &maps()),
            Err(CloudflareError::Denied)
        );
        assert!(ledger.entries().is_empty());
        assert_eq!(
            cf::verify(&s, &ledger, &w, "cf_token", &maps()),
            Ok(vec![(0, State::Stale)])
        );
    }

    #[test]
    fn a_new_worker_is_at_cloudflares_api_with_30_seconds_a_call() {
        let shown = format!("{:?}", CloudflareWorker::new("acct", "script"));
        assert!(shown.contains("\"https://api.cloudflare.com/client/v4\""));
        assert!(shown.contains("timeout: 30s"), "{shown}");
    }

    #[test]
    fn a_timeout_is_rounded_up_to_whole_seconds() {
        let token = sv(TOKEN);
        for (limit, answer) in [(300, 600), (1500, 1700)] {
            let (base, _) = fake(Duration::from_millis(answer));
            let w = CloudflareWorker::new("a", "s")
                .with_base_url(base)
                .with_timeout(Duration::from_millis(limit));
            assert_eq!(w.list(&token), Ok(Vec::new()), "{limit} ms");
        }
        // And there is a bound: 300 ms is one second, so an answer at 2.5 s is too late.
        let (base, _) = fake(Duration::from_millis(2500));
        let w = CloudflareWorker::new("a", "s")
            .with_base_url(base)
            .with_timeout(Duration::from_millis(300));
        assert_eq!(w.list(&token), Err(CloudflareError::TimedOut));
    }

    #[test]
    fn a_secret_value_is_in_no_request_head() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(&dir);
        let (base, heads) = fake(Duration::ZERO);
        let w = CloudflareWorker::new("a", "s").with_base_url(base);
        let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
        assert_eq!(cf::apply(&s, &mut ledger, &w, "cf_token", &maps()), Ok(1));
        let heads = heads.lock().unwrap();
        assert_eq!(heads.len(), 2);
        for h in heads.iter() {
            assert!(h.contains("authorization:"), "control: the head is read");
            assert!(!h.contains(&VALUE.to_lowercase()));
        }
    }

    #[test]
    fn a_name_the_store_lacks_is_the_store_error() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(&dir);
        let (base, _) = fake(Duration::ZERO);
        let w = CloudflareWorker::new("a", "s").with_base_url(base);
        let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
        assert_eq!(
            cf::apply(&s, &mut ledger, &w, "no_such_token", &maps()),
            Err(CloudflareError::Store(StoreError::NotFound))
        );
    }

    #[test]
    fn a_ledger_that_cannot_be_written_is_an_error_after_the_secrets_were_sent() {
        let dir = tempfile::tempdir().unwrap();
        let s = store(&dir);
        let (base, heads) = fake(Duration::ZERO);
        let w = CloudflareWorker::new("a", "s").with_base_url(base);
        let ledger_path = dir.path().join("l.json");
        fs::create_dir(sib(&ledger_path, ".tmp")).unwrap();
        let mut ledger = Ledger::open(&ledger_path).unwrap();
        assert_eq!(
            cf::apply(&s, &mut ledger, &w, "cf_token", &maps()),
            Err(CloudflareError::Ledger)
        );
        assert!(heads.lock().unwrap().iter().any(|h| h.starts_with("patch")));
        assert!(ledger.entries().is_empty(), "nothing was recorded");
    }

    #[test]
    fn a_ledger_ahead_of_an_older_restored_store_is_stale() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = store(&dir);
        let path = dir.path().join("s.secretant");
        let older = fs::read(&path).unwrap();
        s.put("a", sv("two"), BTreeMap::new()).unwrap();
        // A fake that reports `A` as set.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}/client/v4", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for conn in listener.incoming() {
                let Ok(mut c) = conn else { continue };
                let mut buf = [0u8; 8192];
                let _ = c.read(&mut buf);
                let body = r#"{"success":true,"result":[{"name":"A"}]}"#;
                let reply = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = c.write_all(reply.as_bytes());
            }
        });
        let w = CloudflareWorker::new("a", "s").with_base_url(base);
        let mut ledger = Ledger::open(dir.path().join("l.json")).unwrap();
        assert_eq!(cf::apply(&s, &mut ledger, &w, "cf_token", &maps()), Ok(1));
        assert_eq!(
            cf::verify(&s, &ledger, &w, "cf_token", &maps()),
            Ok(vec![(0, State::InSync)])
        );
        fs::write(&path, older).unwrap();
        let restored = FileStore::open(&path, &sv(PASS)).unwrap();
        assert_eq!(
            cf::verify(&restored, &ledger, &w, "cf_token", &maps()),
            Ok(vec![(0, State::Stale)])
        );
    }
}
