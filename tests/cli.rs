// SPDX-License-Identifier: MIT OR Apache-2.0
//! Canary tests for the `secretant` command line. A canary value must come out
//! only where it is meant to: `get` stdout and the child's environment.

use std::io::Write;
use std::process::{Command, Output, Stdio};

const VALUE: &str = "CANARY-value-7f3a91c2e5";
const PASS: &str = "CANARY-pass-2b8d40a6f1";
const NAME: &str = "CANARY_NAME_9c1e";

struct Run {
    store: std::path::PathBuf,
    _dir: tempfile::TempDir,
}

impl Run {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("store.json");
        Run { store, _dir: dir }
    }

    fn cmd(&self, args: &[&str], stdin: &str) -> Output {
        let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
        c.arg("--store")
            .arg(&self.store)
            .arg("--passphrase-env")
            .args(args)
            .env("SECRETANT_PASSPHRASE", PASS)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn no_canary(o: &Output) {
    let all = format!("{}{}", text(&o.stdout), text(&o.stderr));
    assert!(!all.contains(VALUE), "the value leaked: {all}");
    assert!(!all.contains(PASS), "the passphrase leaked: {all}");
}

#[test]
fn put_list_get_rotate() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    let put = r.cmd(&["put", NAME], VALUE);
    assert!(put.status.success());
    no_canary(&put);

    let list = r.cmd(&["list"], "");
    assert!(list.status.success());
    assert_eq!(text(&list.stdout).trim(), NAME);
    no_canary(&list);

    let get = r.cmd(&["get", NAME], "");
    assert_eq!(text(&get.stdout), VALUE);

    // rotate writes version 2 and keeps version 1.
    let rot = r.cmd(&["rotate", NAME], "second\n");
    assert!(rot.status.success());
    assert_eq!(text(&rot.stdout).trim(), "version 2");
    assert_eq!(text(&r.cmd(&["get", NAME], "").stdout), "second");
    assert_eq!(
        text(&r.cmd(&["get", NAME, "--version", "1"], "").stdout),
        VALUE
    );

    // rotate of a name that does not exist is refused and writes nothing.
    let bad = r.cmd(&["rotate", "other"], "x");
    assert_eq!(bad.status.code(), Some(1));
    assert_eq!(text(&r.cmd(&["list"], "").stdout).trim(), NAME);
}

#[test]
fn an_empty_value_is_refused_by_put_and_rotate_and_changes_nothing() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    // Nothing on standard input (a failed command upstream of the pipe), and a bare newline.
    for stdin in ["", "\n", "\r\n"] {
        let o = r.cmd(&["put", NAME], stdin);
        assert_eq!(o.status.code(), Some(1), "put {stdin:?}");
        assert_eq!(
            text(&o.stderr).trim(),
            "secretant: the value is empty; nothing was stored"
        );
    }
    assert!(text(&r.cmd(&["list"], "").stdout).trim().is_empty());
    // An existing secret is not overwritten by an empty rotate.
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let o = r.cmd(&["rotate", NAME], "");
    assert_eq!(o.status.code(), Some(1));
    assert_eq!(text(&r.cmd(&["get", NAME], "").stdout), VALUE);
    assert!(
        text(&r.cmd(&["get", NAME, "--version", "2"], "").stderr).contains("secretant:"),
        "no version 2 exists"
    );
}

#[test]
fn a_value_is_never_an_argument() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    let o = r.cmd(&["put", NAME, VALUE], "");
    assert_eq!(o.status.code(), Some(2), "a value in argv must be refused");
    no_canary(&o);
    // and nothing was written
    assert!(text(&r.cmd(&["list"], "").stdout).trim().is_empty());
}

#[test]
fn errors_name_a_class_only() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());

    let missing = r.cmd(&["get", "CANARY_missing_name"], "");
    assert_eq!(missing.status.code(), Some(1));
    let e = text(&missing.stderr);
    assert!(
        !e.contains("CANARY_missing_name"),
        "an error echoed a name: {e}"
    );
    no_canary(&missing);

    // wrong passphrase through stdin
    let wrong = r.cmd(&["--passphrase-stdin", "get", NAME], "not-the-passphrase\n");
    assert_eq!(wrong.status.code(), Some(1));
    no_canary(&wrong);

    // init over an existing store is refused
    let again = r.cmd(&["init"], "");
    assert_eq!(again.status.code(), Some(1));
}

#[test]
fn recovery_key_opens_the_store() {
    let r = Run::new();
    let init = r.cmd(&["init", "--recovery"], "");
    assert!(init.status.success());
    let key = text(&init.stdout).trim().to_string();
    assert_eq!(key.matches('-').count(), 7, "recovery text shape");
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let got = r.cmd(&["--recovery-stdin", "get", NAME], &format!("{key}\n"));
    assert_eq!(text(&got.stdout), VALUE);
}

fn print_env_command(var: &str) -> Vec<String> {
    if cfg!(windows) {
        vec!["cmd".into(), "/C".into(), format!("echo [%{var}%]")]
    } else {
        vec![
            "sh".into(),
            "-c".into(),
            format!("printf '[%s]' \"${var}\""),
        ]
    }
}

#[test]
fn run_gives_the_child_the_value_and_not_the_passphrase() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());

    let mut args = vec!["run".to_string(), NAME.to_string(), "--".to_string()];
    args.extend(print_env_command(NAME));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let o = r.cmd(&refs, "");
    assert!(o.status.success(), "{}", text(&o.stderr));
    assert!(
        text(&o.stdout).contains(VALUE),
        "the child did not get the value"
    );
    // the value is not in this process's own output besides what the child printed
    assert!(!text(&o.stderr).contains(VALUE));

    // the unlock passphrase must not reach the child
    let mut args = vec!["run".to_string(), NAME.to_string(), "--".to_string()];
    args.extend(print_env_command("SECRETANT_PASSPHRASE"));
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    let o = r.cmd(&refs, "");
    assert!(
        !text(&o.stdout).contains(PASS),
        "the passphrase reached the child"
    );
    assert!(
        text(&o.stdout).contains('['),
        "the child did not run (negative control)"
    );
}

#[test]
fn run_passes_the_childs_exit_code() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let (prog, a, b) = if cfg!(windows) {
        ("cmd", "/C", "exit 7")
    } else {
        ("sh", "-c", "exit 7")
    };
    let o = r.cmd(&["run", NAME, "--", prog, a, b], "");
    assert_eq!(o.status.code(), Some(7));
}

#[test]
fn deliver_plan_apply_verify_never_shows_a_value() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let dir = r._dir.path().to_path_buf();
    let out_file = dir.join("out.secret");
    let manifest = dir.join("m.json");
    let body = serde_json::json!({"placements": [
        {"name": NAME, "file": out_file},
        {"name": NAME, "env_file": dir.join("app.env"), "var": "DB_URL"}
    ]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let m = manifest.to_str().unwrap();

    let plan = r.cmd(&["deliver", "plan", m], "");
    assert!(plan.status.success());
    // Each line names the secret, the word and the target (the env file also its variable).
    let file_line = format!("{NAME} create: {}", out_file.display());
    let env_line = format!("{NAME} create: {} (DB_URL)", dir.join("app.env").display());
    assert_eq!(
        text(&plan.stdout).lines().collect::<Vec<_>>(),
        [file_line.as_str(), env_line.as_str()]
    );
    assert!(!out_file.exists(), "plan must write nothing");
    no_canary(&plan);

    let apply = r.cmd(&["deliver", "apply", m], "");
    assert!(apply.status.success(), "{}", text(&apply.stderr));
    no_canary(&apply);
    assert_eq!(std::fs::read(&out_file).unwrap(), VALUE.as_bytes());

    let ok = r.cmd(&["deliver", "verify", m], "");
    assert!(ok.status.success());
    assert_eq!(
        text(&ok.stdout).lines().collect::<Vec<_>>(),
        [
            format!("{NAME} in-sync: {}", out_file.display()).as_str(),
            format!("{NAME} in-sync: {} (DB_URL)", dir.join("app.env").display()).as_str()
        ]
    );

    // a hand edit is reported as drift, exit 1, and the report holds no value
    std::fs::write(&out_file, b"hand edit").unwrap();
    let drift = r.cmd(&["deliver", "verify", m], "");
    assert_eq!(drift.status.code(), Some(1));
    assert!(text(&drift.stdout).contains(&format!("{NAME} drifted: {}", out_file.display())));
    no_canary(&drift);
    assert!(!text(&drift.stdout).contains("hand edit"));
}

#[test]
fn with_no_terminal_and_no_option_nothing_is_read_from_the_environment() {
    // Piped stdin is not a terminal. The passphrase variable is set, but it is
    // used only when --passphrase-env is given.
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store.json");
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(&store)
        .arg("init")
        .env("SECRETANT_PASSPHRASE", PASS)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    // The program refuses at once and may exit before this write: a broken pipe
    // here is the program having already refused, not a failure of the test.
    let _ = child.stdin.take().unwrap().write_all(PASS.as_bytes());
    let o = child.wait_with_output().unwrap();
    assert_eq!(
        o.status.code(),
        Some(1),
        "init must refuse with no terminal"
    );
    assert!(!store.exists(), "nothing may be created");
    no_canary(&o);
    let err = text(&o.stderr);
    assert!(
        err.contains("--passphrase-stdin"),
        "the error must say what to do: {err}"
    );
}

#[test]
fn passphrase_from_stdin_is_still_available_when_asked_for() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store.json");
    let run = |args: &[&str], stdin: &str| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
        c.arg("--store")
            .arg(&store)
            .arg("--passphrase-stdin")
            .args(args)
            .env_remove("SECRETANT_PASSPHRASE")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = c.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(stdin.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    };
    assert!(
        run(
            &["init"],
            &format!(
                "{PASS}
"
            )
        )
        .status
        .success()
    );
    // first line is the passphrase, the rest is the value
    assert!(
        run(
            &["put", NAME],
            &format!(
                "{PASS}
{VALUE}"
            )
        )
        .status
        .success()
    );
    let got = run(
        &["get", NAME],
        &format!(
            "{PASS}
"
        ),
    );
    assert_eq!(text(&got.stdout), VALUE);
}

// ---- row 7: backup, restore, doctor, export, import ----

const BUNDLE_PASS: &str = "CANARY-bundle-5d27e8b0";

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for c in data.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= c.len() {
                out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

/// Every encoding of `s` a careless writer might leave in a file.
fn encodings(s: &str) -> Vec<Vec<u8>> {
    let bare: String = s.chars().filter(|c| *c != '-').collect();
    let mut v = Vec::new();
    for t in [s.to_string(), bare, s.to_uppercase(), s.to_lowercase()] {
        v.push(t.clone().into_bytes());
        v.push(hex(t.as_bytes()).into_bytes());
        v.push(b64(t.as_bytes()).into_bytes());
        v.push(t.encode_utf16().flat_map(u16::to_le_bytes).collect());
    }
    v
}

fn holds(bytes: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty() && bytes.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn backup_is_ciphertext_holds_no_recovery_text_and_restores() {
    let r = Run::new();
    let init = r.cmd(&["init", "--recovery"], "");
    assert!(init.status.success());
    let recovery = text(&init.stdout).trim().to_string();
    assert_eq!(recovery.len(), 71, "64 hex digits in 8 groups");
    assert!(r.cmd(&["put", NAME], VALUE).status.success());

    let dest = r._dir.path().join("backup.json");
    let b = r.cmd(&["backup", dest.to_str().unwrap()], "");
    assert!(b.status.success());
    no_canary(&b);
    let bytes = std::fs::read(&dest).unwrap();

    // Negative control: the search does find text that is there.
    let mut planted = bytes.clone();
    planted.extend_from_slice(recovery.as_bytes());
    assert!(holds(&planted, recovery.as_bytes()));
    for secret in [recovery.as_str(), VALUE, PASS] {
        for e in encodings(secret) {
            assert!(!holds(&bytes, &e), "a secret is in the backup");
        }
    }
    // The backup is the ciphertext of the store, byte for byte.
    assert_eq!(bytes, std::fs::read(&r.store).unwrap());

    let t = r.cmd(&["restore-test", dest.to_str().unwrap()], "");
    assert!(t.status.success());
    assert!(text(&t.stdout).contains("1 entries, 1 versions"));
    no_canary(&t);

    // Restore into a fresh place, then read the value back.
    let other = Run::new();
    let rs = Command::new(env!("CARGO_BIN_EXE_secretant"))
        .arg("--store")
        .arg(&other.store)
        .arg("--passphrase-env")
        .args(["restore", dest.to_str().unwrap()])
        .env("SECRETANT_PASSPHRASE", PASS)
        .output()
        .unwrap();
    assert!(rs.status.success());
    assert_eq!(text(&other.cmd(&["get", NAME], "").stdout), VALUE);

    // Restoring over an existing store needs --replace and keeps .prev.
    let dest_s = dest.to_str().unwrap();
    let again = other.cmd(&["restore", dest_s], "");
    assert_eq!(again.status.code(), Some(1));
    no_canary(&again);
    let rep = other.cmd(&["restore", dest_s, "--replace"], "");
    assert!(rep.status.success());
    let mut prev = other.store.as_os_str().to_owned();
    prev.push(".prev");
    assert!(std::path::Path::new(&prev).exists());
}

#[test]
fn a_damaged_backup_fails_restore_test_and_restore_loudly() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let dest = r._dir.path().join("backup.json");
    assert!(
        r.cmd(&["backup", dest.to_str().unwrap()], "")
            .status
            .success()
    );
    let mut bytes = std::fs::read(&dest).unwrap();
    let mid = bytes.len() / 2;
    bytes[mid] = if bytes[mid] == b'0' { b'1' } else { b'0' };
    std::fs::write(&dest, &bytes).unwrap();

    let t = r.cmd(&["restore-test", dest.to_str().unwrap()], "");
    assert_eq!(t.status.code(), Some(1));
    no_canary(&t);
    let before = std::fs::read(&r.store).unwrap();
    let rs = r.cmd(&["restore", dest.to_str().unwrap(), "--replace"], "");
    assert_eq!(rs.status.code(), Some(1));
    // The bad backup did not replace the good store.
    assert_eq!(before, std::fs::read(&r.store).unwrap());
}

#[test]
fn a_truncated_backup_or_bundle_fails_loudly_and_changes_nothing() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let backup = r._dir.path().join("backup.json");
    let bundle = r._dir.path().join("bundle.json");
    let (backup_s, bundle_s) = (backup.to_str().unwrap(), bundle.to_str().unwrap());
    assert!(r.cmd(&["backup", backup_s], "").status.success());
    let ex = r.cmd(
        &["export", bundle_s, "--bundle-passphrase-stdin"],
        &format!(
            "{BUNDLE_PASS}
"
        ),
    );
    assert!(ex.status.success());

    for path in [&backup, &bundle] {
        let full = std::fs::read(path).unwrap();
        for keep in [0, 1, full.len() / 2, full.len() - 1] {
            std::fs::write(path, &full[..keep]).unwrap();
            let p = path.to_str().unwrap();
            let before = std::fs::read(&r.store).unwrap();
            let out = if path == &backup {
                let t = r.cmd(&["restore-test", p], "");
                assert_eq!(t.status.code(), Some(1), "restore-test, kept {keep}");
                r.cmd(&["restore", p, "--replace"], "")
            } else {
                r.cmd(
                    &["import", p, "--bundle-passphrase-stdin", "--apply"],
                    &format!(
                        "{BUNDLE_PASS}
"
                    ),
                )
            };
            assert_eq!(out.status.code(), Some(1), "kept {keep} bytes");
            no_canary(&out);
            assert_eq!(before, std::fs::read(&r.store).unwrap());
        }
    }
}

#[test]
fn doctor_reports_in_fixed_sentences_and_fails_on_a_missing_store() {
    let r = Run::new();
    let missing = r.cmd(&["doctor", "--header-only"], "");
    assert_eq!(missing.status.code(), Some(1));
    assert!(text(&missing.stdout).contains("FAIL"));

    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let d = r.cmd(&["doctor"], "");
    assert!(d.status.success());
    let out = text(&d.stdout);
    assert!(
        out.contains("warn"),
        "one wrap and no recovery key are warned: {out}"
    );
    assert!(!out.contains(NAME), "no name in the report");
    assert!(
        !out.contains(&*r.store.to_string_lossy()),
        "no path in the report"
    );
    no_canary(&d);
}

#[test]
fn export_and_import_dry_run_apply_and_conflicts() {
    let a = Run::new();
    assert!(a.cmd(&["init"], "").status.success());
    assert!(a.cmd(&["put", NAME], VALUE).status.success());
    let bundle = a._dir.path().join("bundle.json");
    let bundle_s = bundle.to_str().unwrap();
    let ex = a.cmd(
        &["export", bundle_s, "--bundle-passphrase-stdin"],
        &format!("{BUNDLE_PASS}\n"),
    );
    assert!(ex.status.success());
    no_canary(&ex);
    let bytes = std::fs::read(&bundle).unwrap();
    for secret in [VALUE, BUNDLE_PASS, PASS] {
        for e in encodings(secret) {
            assert!(!holds(&bytes, &e), "a secret is in the bundle");
        }
    }

    let b = Run::new();
    assert!(b.cmd(&["init"], "").status.success());
    let imp = |args: &[&str]| {
        let mut v = vec!["import", bundle_s, "--bundle-passphrase-stdin"];
        v.extend_from_slice(args);
        b.cmd(&v, &format!("{BUNDLE_PASS}\n"))
    };

    // Dry run writes nothing.
    let before = std::fs::read(&b.store).unwrap();
    let dry = imp(&[]);
    assert!(dry.status.success());
    assert!(text(&dry.stdout).contains("new"));
    assert!(text(&dry.stdout).contains("dry run"));
    no_canary(&dry);
    assert_eq!(before, std::fs::read(&b.store).unwrap());
    assert_eq!(text(&b.cmd(&["list"], "").stdout).trim(), "");

    // A wrong bundle passphrase fails with a class only.
    let wrong = b.cmd(
        &["import", bundle_s, "--bundle-passphrase-stdin", "--apply"],
        "not-the-bundle-passphrase\n",
    );
    assert_eq!(wrong.status.code(), Some(1));
    no_canary(&wrong);

    let ap = imp(&["--apply"]);
    assert!(ap.status.success());
    assert!(text(&ap.stdout).contains("1 added"));
    assert_eq!(text(&b.cmd(&["get", NAME], "").stdout), VALUE);

    // The name is in both now: no choice means refused and nothing written.
    let snapshot = std::fs::read(&b.store).unwrap();
    let conflict = imp(&["--apply"]);
    assert_eq!(conflict.status.code(), Some(1));
    assert_eq!(snapshot, std::fs::read(&b.store).unwrap());
    let keep = imp(&["--apply", "--conflict", "keep"]);
    assert!(text(&keep.stdout).contains("1 kept"));
    let rep = imp(&["--apply", "--conflict", "replace"]);
    assert!(text(&rep.stdout).contains("1 replaced"));
    // Nothing deleted: the replaced value is a new version 2; version 1 stays.
    assert_eq!(
        text(&b.cmd(&["get", NAME, "--version", "2"], "").stdout),
        VALUE
    );
    assert_eq!(
        text(&b.cmd(&["get", NAME, "--version", "1"], "").stdout),
        VALUE
    );
}

// ---- an empty passphrase protects nothing and is refused everywhere ----

/// Run with an explicit stdin and environment passphrase (None: variable unset).
fn run_raw(store: &std::path::Path, args: &[&str], stdin: &str, env_pass: Option<&str>) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(store)
        .args(args)
        .env_remove("SECRETANT_PASSPHRASE")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(p) = env_pass {
        c.env("SECRETANT_PASSPHRASE", p);
    }
    let mut child = c.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn an_empty_bundle_passphrase_is_refused_and_no_bundle_is_written() {
    let a = Run::new();
    assert!(a.cmd(&["init"], "").status.success());
    assert!(a.cmd(&["put", NAME], VALUE).status.success());
    let bundle = a._dir.path().join("bundle.json");
    let bundle_s = bundle.to_str().unwrap();
    // End of input, an empty line, and a bare CRLF all mean "empty".
    for stdin in ["", "\n", "\r\n"] {
        let o = a.cmd(&["export", bundle_s, "--bundle-passphrase-stdin"], stdin);
        assert_eq!(
            o.status.code(),
            Some(1),
            "empty bundle passphrase {stdin:?}"
        );
        assert!(!bundle.exists(), "no bundle was written");
        no_canary(&o);
    }
    // Control: a real passphrase still works with the same flags.
    let ok = a.cmd(
        &["export", bundle_s, "--bundle-passphrase-stdin"],
        &format!("{BUNDLE_PASS}\n"),
    );
    assert!(ok.status.success());
}

#[test]
fn an_empty_passphrase_is_refused_by_init_and_by_every_unlock() {
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("store.json");
    // init: empty stdin line and empty environment variable.
    let a = run_raw(&store, &["--passphrase-stdin", "init"], "\n", None);
    assert_eq!(a.status.code(), Some(1));
    assert!(!store.exists());
    let b = run_raw(&store, &["--passphrase-env", "init"], "", Some(""));
    assert_eq!(b.status.code(), Some(1));
    assert!(!store.exists());
    // Control: a real passphrase creates the store.
    let ok = run_raw(
        &store,
        &["--passphrase-stdin", "init"],
        &format!("{PASS}\n"),
        None,
    );
    assert!(ok.status.success());
    let backup = dir.path().join("b.json");
    let bs = backup.to_str().unwrap();
    assert!(run_raw(&store, &["backup", bs], "", None).status.success());
    // restore-test, restore and doctor go through the same unlock: an empty
    // passphrase is refused as empty (not tried as a wrong one).
    for (flag, stdin, env) in [
        ("--passphrase-stdin", "\n", None),
        ("--passphrase-env", "", Some("")),
    ] {
        for args in [vec!["restore-test", bs], vec!["doctor"]] {
            let mut full = vec![flag];
            full.extend(args);
            let o = run_raw(&store, &full, stdin, env);
            assert_eq!(o.status.code(), Some(1));
            assert!(
                text(&o.stderr).contains("empty"),
                "refused as empty: {}",
                text(&o.stderr)
            );
        }
    }
}

#[test]
fn help_and_version_work_and_a_mistake_is_one_fixed_sentence() {
    let r = Run::new();
    for flag in ["--help", "-h"] {
        let o = r.cmd(&[flag], "");
        assert_eq!(o.status.code(), Some(0), "{flag}");
        let out = text(&o.stdout);
        assert!(out.contains("Usage") && out.contains("restore-test") && out.contains("deliver"));
    }
    let sub = r.cmd(&["put", "--help"], "");
    assert_eq!(sub.status.code(), Some(0));
    assert!(text(&sub.stdout).contains("Usage"));
    for flag in ["--version", "-V"] {
        let o = r.cmd(&[flag], "");
        assert_eq!(o.status.code(), Some(0), "{flag}");
        assert_eq!(
            text(&o.stdout).trim(),
            format!("secretant {}", env!("CARGO_PKG_VERSION"))
        );
    }
    // No command, an unknown flag, an unknown command: exit 2, fixed sentence, nothing typed echoed.
    for args in [
        &[][..],
        &["--no-such-flag-CANARYx"][..],
        &["no-such-command-CANARYx"][..],
    ] {
        let o = r.cmd(args, "");
        assert_eq!(o.status.code(), Some(2), "{args:?}");
        let err = text(&o.stderr);
        assert!(
            err.contains("wrong usage") && !err.contains("CANARYx"),
            "{err}"
        );
    }
}

/// Run `deliver plan` on a manifest body and return what it printed on stderr and whether it succeeded.
fn plan_with(r: &Run, body: &str) -> (bool, String) {
    let m = r._dir.path().join("bad.json");
    std::fs::write(&m, body).unwrap();
    let o = r.cmd(&["deliver", "plan", m.to_str().unwrap()], "");
    no_canary(&o);
    (o.status.success(), text(&o.stderr))
}

#[test]
fn a_bad_manifest_names_the_field_and_never_echoes_a_value() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    let planted = "CANARY-manifest-4e7a19b3";
    let cases: Vec<(String, &str)> = vec![
        ("{}".into(), "needs a top-level \"placements\" list"),
        (
            r#"{"placements": 5}"#.into(),
            "\"placements\" must be a list",
        ),
        (
            r#"{"placements": [7]}"#.into(),
            "placements[0] must be an object",
        ),
        (
            r#"{"placements": [{"file": "/x"}]}"#.into(),
            "placements[0] needs \"name\"",
        ),
        // A value in the wrong field: the message names the field, never the value.
        (
            format!(r#"{{"placements": [{{"name": ["{planted}"], "file": "/x"}}]}}"#),
            "placements[0] \"name\" must be a string",
        ),
        (
            format!(r#"{{"placements": [{{"name": "A", "file": 3, "x": "{planted}"}}]}}"#),
            "placements[0] \"file\" must be a string",
        ),
        (
            r#"{"placements": [{"name": "A"}]}"#.into(),
            "placements[0] needs either \"file\" alone, or \"env_file\" together with \"var\"",
        ),
        (
            format!(r#"{{"placements": [{{"name": "A", "file": "/x", "var": "{planted}"}}]}}"#),
            "placements[0] needs either",
        ),
        ("{not json".into(), "not valid JSON (line 1, column"),
    ];
    for (body, expect) in &cases {
        let (ok, err) = plan_with(&r, body);
        assert!(!ok, "should have been refused: {body}");
        assert!(err.contains(expect), "wanted {expect:?} in {err:?}");
        assert!(
            !err.contains(planted),
            "a value from the manifest was echoed: {err:?}"
        );
    }
}

#[test]
fn the_readme_manifest_example_is_a_working_manifest() {
    let readme =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/README.md")).unwrap();
    let start = readme.find("```json").expect("README has a json example") + "```json".len();
    let block = &readme[start..start + readme[start..].find("```").unwrap()];
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", "API_TOKEN"], VALUE).status.success());
    let dir = r._dir.path().to_string_lossy().replace('\\', "/");
    let body = block.replace("/run/app", &dir);
    let m = r._dir.path().join("readme.json");
    std::fs::write(&m, body).unwrap();
    let plan = r.cmd(&["deliver", "plan", m.to_str().unwrap()], "");
    no_canary(&plan);
    assert!(plan.status.success(), "{}", text(&plan.stderr));
}

#[test]
fn deliver_names_the_target_and_the_cause_and_plan_agrees_with_apply() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let dir = r._dir.path().to_path_buf();
    let target = dir.join("not-yet").join("out.secret");
    let manifest = dir.join("m.json");
    let body = serde_json::json!({"placements": [{"name": NAME, "file": target}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let m = manifest.to_str().unwrap();
    let shown = target.display().to_string();

    // The parent directory is missing: plan says so (not "create") and exits 1 ...
    let plan = r.cmd(&["deliver", "plan", m], "");
    no_canary(&plan);
    let out = text(&plan.stdout);
    assert!(!plan.status.success(), "{out}");
    assert!(out.contains("blocked"), "{out}");
    assert!(!out.contains("create"), "{out}");
    assert!(out.contains(&shown), "the target path is named: {out}");
    // ... and apply fails the same placement, naming the path and the cause.
    let apply = r.cmd(&["deliver", "apply", m], "");
    no_canary(&apply);
    let out = text(&apply.stdout);
    assert!(!apply.status.success(), "{out}");
    assert!(out.contains("parent directory does not exist"), "{out}");
    assert!(out.contains(&shown), "{out}");
    assert!(!target.exists());

    // With the directory in place, plan says create and apply places it.
    std::fs::create_dir(dir.join("not-yet")).unwrap();
    let plan = r.cmd(&["deliver", "plan", m], "");
    assert!(plan.status.success());
    assert!(text(&plan.stdout).contains("create"));
    let apply = r.cmd(&["deliver", "apply", m], "");
    no_canary(&apply);
    assert!(apply.status.success(), "{}", text(&apply.stdout));
    assert!(text(&apply.stdout).contains("placed version 1: "));
}

#[cfg(windows)]
#[test]
fn a_git_bash_style_path_is_named_as_the_problem_on_windows() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    let (ok, err) = plan_with(
        &r,
        r#"{"placements": [{"name": "A", "file": "/c/Users/x/token"}]}"#,
    );
    assert!(!ok);
    assert!(
        err.contains("placements[0]") && err.contains("Git Bash"),
        "{err}"
    );
    assert!(
        !err.contains("/c/Users/x/token"),
        "the path is not echoed: {err}"
    );
}

#[test]
fn deliver_verify_reports_loose_permissions_and_apply_repairs_them() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let dir = r._dir.path().to_path_buf();
    let out_file = dir.join("loose.secret");
    let manifest = dir.join("m.json");
    let body = serde_json::json!({"placements": [{"name": NAME, "file": out_file}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let m = manifest.to_str().unwrap();
    assert!(r.cmd(&["deliver", "apply", m], "").status.success());

    // loosen the file by hand: group and others may read it
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&out_file, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    #[cfg(windows)]
    {
        let ok = Command::new("icacls")
            .arg(&out_file)
            .args(["/grant", "*S-1-1-0:R"])
            .output()
            .unwrap()
            .status
            .success();
        assert!(ok, "icacls could not loosen the file");
    }

    let loose = r.cmd(&["deliver", "verify", m], "");
    assert_eq!(loose.status.code(), Some(1));
    assert_eq!(
        text(&loose.stdout).lines().collect::<Vec<_>>(),
        [format!("{NAME} loose-permissions: {}", out_file.display()).as_str()]
    );
    no_canary(&loose);

    assert!(r.cmd(&["deliver", "apply", m], "").status.success());
    let ok = r.cmd(&["deliver", "verify", m], "");
    assert!(ok.status.success(), "{}", text(&ok.stdout));
    assert!(text(&ok.stdout).contains(&format!("{NAME} in-sync:")));
}

/// Every STRIDE-th byte is changed in the two command-line sweeps below (a process per byte; the store and
/// backup sweeps in `tests/flipped_bytes.rs` cover every position).
const STRIDE: usize = 9;

/// One byte changed across an export bundle: the dry-run import must be refused (exit 1) or
/// say exactly what it says for the untouched bundle (exit 0); the output holds no value.
#[test]
fn flipped_byte_in_a_bundle_is_refused_with_exit_1_or_imports_the_same_contents() {
    let a = Run::new();
    assert!(a.cmd(&["init"], "").status.success());
    assert!(a.cmd(&["put", NAME], VALUE).status.success());
    let bundle = a._dir.path().join("bundle.json");
    let ex = a.cmd(
        &[
            "export",
            bundle.to_str().unwrap(),
            "--bundle-passphrase-stdin",
        ],
        &format!("{BUNDLE_PASS}\n"),
    );
    assert!(ex.status.success());
    let good = std::fs::read(&bundle).unwrap();

    let b = Run::new();
    assert!(b.cmd(&["init"], "").status.success());
    let bad_path = b._dir.path().join("bad-bundle.json");
    let import = |path: &std::path::Path| {
        b.cmd(
            &[
                "import",
                path.to_str().unwrap(),
                "--bundle-passphrase-stdin",
            ],
            &format!("{BUNDLE_PASS}\n"),
        )
    };
    let control = import(&bundle);
    assert!(control.status.success(), "{}", text(&control.stderr));

    // Each position costs a process and a key derivation, so every STRIDE-th byte is tried, plus the last.
    let mut refused = 0;
    let mut tried = 0;
    for i in (0..good.len()).step_by(STRIDE).chain([good.len() - 1]) {
        tried += 1;
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        std::fs::write(&bad_path, &bad).unwrap();
        let o = import(&bad_path);
        no_canary(&o);
        match o.status.code() {
            Some(1) => refused += 1,
            Some(0) => assert_eq!(text(&o.stdout), text(&control.stdout), "byte {i}"),
            other => panic!("byte {i}: exit {other:?}"),
        }
    }
    assert!(refused * 2 > tried, "only {refused} of {tried} refused");
    assert_eq!(text(&b.cmd(&["list"], "").stdout).trim(), "");
}

/// One byte changed across a delivery manifest: `deliver plan` either refuses (exit 1) or
/// plans (exit 0); a refusal is a typed error and the output holds no value.
#[test]
fn flipped_byte_in_a_manifest_is_refused_with_exit_1_or_planned() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let dir = r._dir.path().to_path_buf();
    let body = serde_json::json!({"placements": [
        {"name": NAME, "file": dir.join("out.secret")},
        {"name": NAME, "env_file": dir.join("app.env"), "var": "DB_URL"}
    ]})
    .to_string();
    let good = body.into_bytes();
    let manifest = dir.join("m.json");
    std::fs::write(&manifest, &good).unwrap();
    assert!(
        r.cmd(&["deliver", "plan", manifest.to_str().unwrap()], "")
            .status
            .success()
    );

    let bad_path = dir.join("bad.json");
    let mut refused = 0;
    for i in (0..good.len()).step_by(STRIDE).chain([good.len() - 1]) {
        let mut bad = good.clone();
        bad[i] ^= 0x01;
        std::fs::write(&bad_path, &bad).unwrap();
        let o = r.cmd(&["deliver", "plan", bad_path.to_str().unwrap()], "");
        no_canary(&o);
        match o.status.code() {
            Some(1) => refused += 1,
            Some(0) => {}
            other => panic!("byte {i}: exit {other:?}"),
        }
        assert!(
            !dir.join("out.secret").exists(),
            "byte {i}: plan wrote a file"
        );
    }
    assert!(
        refused > 0,
        "no flip was refused, so the loop tested nothing"
    );
}

#[test]
fn delete_needs_the_name_typed_back_and_prints_no_value() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());
    let before = std::fs::read(&r.store).unwrap();

    // no terminal and no --confirm: refused, nothing changes
    let none = r.cmd(&["delete", NAME], "");
    assert_eq!(none.status.code(), Some(1));
    assert!(
        text(&none.stderr).contains(
            "no terminal to confirm on: pass --confirm with the name; nothing was deleted"
        ),
        "{}",
        text(&none.stderr)
    );
    no_canary(&none);
    // a --confirm that is not the name: refused, nothing changes
    let wrong = r.cmd(&["delete", NAME, "--confirm", "something-else"], "");
    assert_eq!(wrong.status.code(), Some(1));
    assert!(
        text(&wrong.stderr).contains("the name typed does not match; nothing was deleted"),
        "{}",
        text(&wrong.stderr)
    );
    no_canary(&wrong);
    // an unknown name: refused
    let unknown = r.cmd(&["delete", "nope", "--confirm", "nope"], "");
    assert_eq!(unknown.status.code(), Some(1));
    assert!(
        text(&unknown.stderr).contains("no such entry"),
        "{}",
        text(&unknown.stderr)
    );
    assert_eq!(before, std::fs::read(&r.store).unwrap());
    assert_eq!(text(&r.cmd(&["get", NAME], "").stdout), VALUE);

    // the right name deletes it, and the output holds the name and the version only
    let done = r.cmd(&["delete", NAME, "--confirm", NAME], "");
    assert!(done.status.success(), "{}", text(&done.stderr));
    no_canary(&done);
    assert_eq!(
        text(&done.stdout).trim(),
        format!("{NAME} deleted (last version 1)")
    );
    assert_eq!(r.cmd(&["get", NAME], "").status.code(), Some(1));
    assert_eq!(text(&r.cmd(&["list"], "").stdout).trim(), "");
    let gone = r.cmd(&["list", "--deleted"], "");
    assert!(text(&gone.stdout).starts_with(&format!("{NAME} deleted (last version 1, at ")));
    no_canary(&gone);

    // the entry is not in the store file or its previous generation after --purge-previous
    assert!(r.cmd(&["put", "second"], "x").status.success());
    let purge = r.cmd(
        &[
            "delete",
            "second",
            "--confirm",
            "second",
            "--purge-previous",
        ],
        "",
    );
    assert!(purge.status.success());
    let mut prev = r.store.as_os_str().to_owned();
    prev.push(".prev");
    assert!(!std::path::Path::new(&prev).exists());
    // a put of the deleted name continues after its last version
    assert_eq!(
        text(&r.cmd(&["put", NAME], VALUE).stdout).trim(),
        "version 2"
    );
}

/// `delete` with no `--confirm` asks for the name when stdin is a terminal.
/// `script` (util-linux) supplies the pseudo-terminal.
#[cfg(target_os = "linux")]
#[test]
fn delete_on_a_terminal_asks_for_the_name() {
    let r = Run::new();
    assert!(r.cmd(&["init"], "").status.success());
    assert!(r.cmd(&["put", NAME], VALUE).status.success());

    let line = format!(
        "'{}' --store '{}' --passphrase-env delete {NAME}",
        env!("CARGO_BIN_EXE_secretant"),
        r.store.display()
    );
    let mut child = Command::new("script")
        .args(["-qec", &line, "/dev/null"])
        .env("SECRETANT_PASSPHRASE", PASS)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Keep stdin open until the command ends: closing it can hang up the terminal.
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut seen = Vec::new();
    let mut byte = [0u8; 1];
    while !seen.ends_with(b"delete it: ") {
        if std::io::Read::read(&mut stdout, &mut byte).unwrap() == 0 {
            break;
        }
        seen.push(byte[0]);
    }
    let asked = text(&seen);
    assert!(asked.contains("Type the name to delete it: "), "{asked}");
    // The name is read with echo off; wait for that before typing.
    std::thread::sleep(std::time::Duration::from_millis(500));
    stdin.write_all(format!("{NAME}\n").as_bytes()).unwrap();
    std::io::Read::read_to_end(&mut stdout, &mut seen).unwrap();
    assert!(child.wait().unwrap().success(), "{}", text(&seen));
    drop(stdin);

    assert_eq!(text(&r.cmd(&["list"], "").stdout).trim(), "");
}
