// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sentences of the README about the command line, one test per group. A test is named for what the
//! README promises, so a change that breaks the promise names it.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const PASS: &str = "CANARY-pass-61d0c4b97e";
const BUNDLE_PASS: &str = "CANARY-bundle-0f3a28d6c1";

struct Run {
    dir: tempfile::TempDir,
    store: PathBuf,
}

impl Run {
    /// A directory with no store in it yet.
    fn empty() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let store = dir.path().join("store.json");
        Run { dir, store }
    }

    /// A store that `init` has just made.
    fn new() -> Self {
        let r = Run::empty();
        ok(&r.cmd(&["init"], ""));
        r
    }

    fn path(&self, name: &str) -> String {
        self.dir.path().join(name).to_str().unwrap().to_string()
    }

    fn cmd(&self, args: &[&str], stdin: &str) -> Output {
        let mut full = vec!["--passphrase-env"];
        full.extend_from_slice(args);
        raw(&self.store, &full, stdin)
    }

    fn put(&self, name: &str, value: &str) {
        ok(&self.cmd(&["put", name], value));
    }

    fn get(&self, name: &str) -> String {
        text(&ok(&self.cmd(&["get", name], "")).stdout)
    }
}

fn raw(store: &Path, args: &[&str], stdin: &str) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_secretant"));
    c.arg("--store")
        .arg(store)
        .args(args)
        .env("SECRETANT_PASSPHRASE", PASS)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = c.spawn().unwrap();
    // A refusal may exit before the write; that is not the test's failure.
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    child.wait_with_output().unwrap()
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

fn ok(o: &Output) -> &Output {
    assert!(o.status.success(), "{}{}", text(&o.stdout), text(&o.stderr));
    o
}

fn lines(o: &Output) -> Vec<String> {
    text(&o.stdout).lines().map(str::to_string).collect()
}

/// Exit 1 with `needle` on stderr.
fn refused(o: &Output, needle: &str) {
    assert_eq!(o.status.code(), Some(1), "{}", text(&o.stdout));
    let e = text(&o.stderr);
    assert!(e.contains(needle), "wanted {needle:?} in {e:?}");
}

#[test]
fn init_prints_nothing_put_prints_the_version_and_run_takes_several_names() {
    let r = Run::empty();
    let init = r.cmd(&["init"], "");
    ok(&init);
    assert_eq!(text(&init.stdout), "");
    assert_eq!(lines(ok(&r.cmd(&["put", "A"], "one"))), ["version 1"]);
    r.put("B", "two");
    let script: &[&str] = if cfg!(windows) {
        &["cmd", "/C", "echo [%A%][%B%]"]
    } else {
        &["sh", "-c", "echo \"[$A][$B]\""]
    };
    let mut args = vec!["run", "A,B", "--"];
    args.extend_from_slice(script);
    assert_eq!(lines(ok(&r.cmd(&args, ""))), ["[one][two]"]);
}

#[test]
fn help_lists_every_command_the_readme_names() {
    let r = Run::empty();
    let help = text(&ok(&r.cmd(&["--help"], "")).stdout);
    let listed: Vec<&str> = help
        .lines()
        .filter_map(|l| l.strip_prefix("  "))
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    for command in "init put rotate get list delete retire run backup restore-test restore doctor export import deliver cloudflare".split(' ') {
        // `cloudflare` is listed only by a build with that feature.
        if command == "cloudflare" && !cfg!(feature = "cloudflare") {
            continue;
        }
        assert!(listed.contains(&command), "{command} is not in --help: {help}");
    }
}

#[test]
fn backup_never_overwrites_needs_its_directory_and_says_what_it_did() {
    let r = Run::new();
    r.put("A", "one");
    let dest = r.path("backup.json");
    assert_eq!(
        lines(ok(&r.cmd(&["backup", &dest], ""))),
        ["backup written"]
    );
    let before = std::fs::read(&dest).unwrap();
    refused(
        &r.cmd(&["backup", &dest], ""),
        "a store already exists at that path",
    );
    assert_eq!(std::fs::read(&dest).unwrap(), before);
    refused(
        &r.cmd(&["backup", &r.path("none/b.json")], ""),
        "a file operation failed",
    );
}

#[test]
fn restore_says_what_it_did_keeps_the_old_file_as_prev_and_brings_back_a_deleted_entry() {
    let r = Run::new();
    r.put("A", "one");
    r.put("B", "two");
    let dest = r.path("backup.json");
    ok(&r.cmd(&["backup", &dest], ""));
    ok(&r.cmd(&["delete", "B", "--confirm", "B"], ""));
    let replaced = std::fs::read(&r.store).unwrap();

    refused(
        &r.cmd(&["restore", &dest], ""),
        "a store already exists at that path",
    );
    assert_eq!(std::fs::read(&r.store).unwrap(), replaced);
    assert_eq!(
        lines(ok(&r.cmd(&["restore", &dest, "--replace"], ""))),
        ["restored: 2 entries, 2 versions"]
    );
    assert_eq!(std::fs::read(r.path("store.json.prev")).unwrap(), replaced);
    assert_eq!(r.get("B"), "two");
    assert_eq!(
        lines(ok(&r.cmd(&["list", "--deleted"], ""))),
        Vec::<String>::new()
    );

    let elsewhere = r.dir.path().join("none").join("s.json");
    refused(
        &raw(&elsewhere, &["--passphrase-env", "restore", &dest], ""),
        "a file operation failed",
    );
}

#[test]
fn one_export_leaves_the_bundle_and_an_empty_prev_and_never_overwrites() {
    let r = Run::new();
    r.put("A", "one");
    let bundle = r.path("bundle.json");
    let export = |dest: &str| {
        r.cmd(
            &["export", dest, "--bundle-passphrase-stdin"],
            &format!("{BUNDLE_PASS}\n"),
        )
    };
    assert_eq!(lines(ok(&export(&bundle))), ["exported 1 entries"]);
    let prev = PathBuf::from(r.path("bundle.json.prev"));
    let listed = raw(
        &prev,
        &["--passphrase-stdin", "list"],
        &format!("{BUNDLE_PASS}\n"),
    );
    assert_eq!(lines(ok(&listed)), Vec::<String>::new());
    refused(&export(&bundle), "a store already exists at that path");
    refused(&export(&r.path("none/b.json")), "a file operation failed");

    // Both passphrases on standard input: the store's first, the bundle's next.
    let second = r.path("second.json");
    ok(&raw(
        &r.store,
        &[
            "--passphrase-stdin",
            "export",
            &second,
            "--bundle-passphrase-stdin",
        ],
        &format!("{PASS}\n{BUNDLE_PASS}\n"),
    ));
    let listed = raw(
        Path::new(&second),
        &["--passphrase-stdin", "list"],
        &format!("{BUNDLE_PASS}\n"),
    );
    assert_eq!(lines(ok(&listed)), ["A"]);
}

#[test]
fn with_no_terminal_the_commands_that_need_an_unlock_stop_and_backup_does_not() {
    let r = Run::new();
    r.put("A", "one");
    let dest = r.path("backup.json");
    ok(&raw(&r.store, &["backup", &dest], ""));
    let new = r.path("new.json");
    for args in [
        vec!["restore-test", &dest],
        vec!["restore", &dest, "--replace"],
        vec!["export", &new],
        vec!["import", &dest],
        vec!["doctor"],
    ] {
        refused(&raw(&r.store, &args, ""), "no terminal to ask on");
    }
    // With the store unlocked, the bundle passphrase is what is missing.
    refused(&r.cmd(&["export", &new], ""), "no terminal to ask on");
    refused(&r.cmd(&["import", &dest], ""), "no terminal to ask on");
    assert!(!Path::new(&new).exists());
    ok(&raw(&r.store, &["doctor", "--header-only"], ""));
}

#[test]
fn doctor_prints_one_level_per_line_and_exits_1_only_on_fail() {
    let r = Run::new();
    r.put("A", "one");
    let d = r.cmd(&["doctor"], "");
    ok(&d);
    let out = lines(&d);
    assert!(
        out.iter()
            .all(|l| l.starts_with("ok  ") || l.starts_with("warn")),
        "{out:?}"
    );
    let warns: Vec<&String> = out.iter().filter(|l| l.starts_with("warn")).collect();
    assert!(
        warns.iter().any(|l| l.contains("only one way to open")),
        "{out:?}"
    );
    assert!(
        warns.iter().any(|l| l.contains("no recovery key")),
        "{out:?}"
    );

    std::fs::write(&r.store, b"not a store").unwrap();
    let d = r.cmd(&["doctor"], "");
    assert_eq!(d.status.code(), Some(1));
    assert!(lines(&d).iter().any(|l| l.starts_with("FAIL")));
}

#[test]
fn import_lists_what_it_would_do_keep_keeps_yours_and_replace_adds_after_your_last() {
    let a = Run::new();
    a.put("A", "bundle-old");
    a.put("A", "bundle-new");
    a.put("B", "b");
    let bundle = a.path("bundle.json");
    ok(&a.cmd(
        &["export", &bundle, "--bundle-passphrase-stdin"],
        &format!("{BUNDLE_PASS}\n"),
    ));

    let b = Run::new();
    for v in ["mine-1", "mine-2", "mine-3"] {
        b.put("A", v);
    }
    let import = |more: &[&str]| {
        let mut args = vec!["import", bundle.as_str(), "--bundle-passphrase-stdin"];
        args.extend_from_slice(more);
        b.cmd(&args, &format!("{BUNDLE_PASS}\n"))
    };
    assert_eq!(
        lines(ok(&import(&[]))),
        [
            "exists A (2 versions)",
            "new    B (1 versions)",
            "dry run: nothing was written; add --apply to import"
        ]
    );
    assert_eq!(
        lines(ok(&import(&["--apply", "--conflict", "keep"]))),
        ["imported: 1 added, 0 replaced, 1 kept"]
    );
    assert_eq!(b.get("A"), "mine-3");
    assert_eq!(
        lines(ok(&import(&["--apply", "--conflict", "replace"]))),
        ["imported: 0 added, 2 replaced, 0 kept"]
    );
    assert_eq!(b.get("A"), "bundle-new");
    let version = |n: &str| text(&ok(&b.cmd(&["get", "A", "--version", n], "")).stdout);
    assert_eq!(version("4"), "bundle-new");
    assert_eq!(version("3"), "mine-3");
    assert_eq!(version("1"), "mine-1");
}

#[test]
fn deliver_says_each_word_and_keeps_a_ledger_beside_the_manifest() {
    let r = Run::new();
    r.put("A", "one");
    let target = r.path("out");
    let lost = r.path("none/out");
    let manifest = r.path("manifest.json");
    let body = serde_json::json!({"placements": [
        {"name": "A", "file": target},
        {"name": "A", "file": lost}
    ]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let deliver = |verb: &str| r.cmd(&["deliver", verb, &manifest], "");
    let words = |o: &Output| -> Vec<String> {
        lines(o)
            .iter()
            .map(|l| l.split([' ', ':']).nth(1).unwrap_or("").to_string())
            .collect()
    };

    assert_eq!(words(&deliver("plan")), ["create", "blocked"]);
    assert_eq!(words(&deliver("apply")), ["placed", "failed"]);
    let ledger = std::fs::read_to_string(r.path("manifest.json.ledger.json")).unwrap();
    assert!(!ledger.contains("one\""), "a value is in the ledger");
    assert_eq!(words(&deliver("plan")), ["unchanged", "blocked"]);
    assert_eq!(words(&deliver("verify")), ["in-sync", "missing"]);

    r.put("A", "two");
    assert_eq!(words(&deliver("plan")), ["update", "blocked"]);
    assert_eq!(words(&deliver("verify")), ["stale", "missing"]);

    ok(&r.cmd(&["delete", "A", "--confirm", "A"], ""));
    let gone = deliver("verify");
    assert_eq!(gone.status.code(), Some(1));
    assert_eq!(words(&gone), ["unreadable", "unreadable"]);
}

#[test]
fn deliver_exits_0_when_all_is_well_and_1_when_a_placement_is_not() {
    let r = Run::new();
    r.put("A", "one");
    let target = r.path("out");
    let manifest = r.path("manifest.json");
    let body = serde_json::json!({"placements": [{"name": "A", "file": target}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let run = |verb: &str, word: &str, code: i32| {
        let o = r.cmd(&["deliver", verb, &manifest], "");
        let got: Vec<String> = lines(&o)
            .iter()
            .map(|l| l.split([' ', ':']).nth(1).unwrap_or("").to_string())
            .collect();
        assert_eq!(got, [word], "{verb}");
        assert_eq!(o.status.code(), Some(code), "{verb} {word}");
    };

    run("plan", "create", 0);
    run("apply", "placed", 0);
    run("plan", "unchanged", 0);
    run("verify", "in-sync", 0);

    r.put("A", "two");
    run("plan", "update", 0);
    run("verify", "stale", 1);
    std::fs::write(&target, "edited by hand").unwrap();
    run("verify", "drifted", 1);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        run("apply", "placed", 0);
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644)).unwrap();
        run("verify", "loose-permissions", 1);
    }
}

#[test]
fn a_deleted_name_is_blocked_at_plan_and_every_env_file_line_names_the_variable() {
    let r = Run::new();
    r.put("A", "one");
    let target = r.path("app.env");
    let manifest = r.path("manifest.json");
    let body = serde_json::json!({"placements": [
        {"name": "A", "env_file": target, "var": "DB_URL"}
    ]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let deliver = |verb: &str| r.cmd(&["deliver", verb, &manifest], "");
    ok(&deliver("apply"));
    let placed = std::fs::read(&target).unwrap();
    ok(&r.cmd(&["delete", "A", "--confirm", "A"], ""));

    for (verb, word) in [("apply", "failed"), ("plan", "blocked")] {
        let o = deliver(verb);
        assert_eq!(o.status.code(), Some(1), "{verb}");
        let out = lines(&o);
        assert!(
            out[0].starts_with(&format!("A {word}: no such entry")),
            "{out:?}"
        );
        assert!(out[0].ends_with(&format!("{target} (DB_URL)")), "{out:?}");
    }
    assert_eq!(std::fs::read(&target).unwrap(), placed);
}

#[test]
fn a_deleted_name_that_returns_by_put_restore_or_import_is_delivered_again() {
    let r = Run::new();
    r.put("A", "one");
    let target = r.path("token");
    let manifest = r.path("manifest.json");
    let body = serde_json::json!({"placements": [{"name": "A", "file": target}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let word = |verb: &str| {
        let o = r.cmd(&["deliver", verb, &manifest], "");
        let line = lines(&o).remove(0);
        let word = line.split_whitespace().nth(1).unwrap();
        word.trim_end_matches(':').to_string()
    };
    let delete = || ok(&r.cmd(&["delete", "A", "--confirm", "A"], "")).status;
    assert_eq!(word("apply"), "placed");
    let backup = r.path("backup.json");
    ok(&raw(&r.store, &["backup", &backup], ""));
    let bundle = r.path("bundle.json");
    let export = ["export", &bundle, "--bundle-passphrase-stdin"];
    ok(&r.cmd(&export, &format!("{BUNDLE_PASS}\n")));

    delete();
    r.put("A", "two");
    assert_eq!(word("plan"), "update");
    assert_eq!(word("verify"), "version-gone");
    assert_eq!(word("apply"), "placed");
    assert_eq!(word("verify"), "in-sync");

    delete();
    ok(&r.cmd(&["restore", &backup, "--replace"], ""));
    assert_eq!(word("plan"), "update");
    assert_eq!(word("verify"), "version-gone");
    assert_eq!(word("apply"), "placed");
    assert_eq!(std::fs::read_to_string(&target).unwrap(), "one");

    delete();
    let import = ["import", &bundle, "--bundle-passphrase-stdin", "--apply"];
    ok(&r.cmd(&import, &format!("{BUNDLE_PASS}\n")));
    assert_eq!(word("plan"), "unchanged");
    assert_eq!(word("verify"), "in-sync");
}

#[test]
fn init_makes_the_parent_directory() {
    let r = Run::empty();
    let store = r.dir.path().join("a").join("b").join("store.json");
    ok(&raw(&store, &["--passphrase-env", "init"], ""));
    assert!(store.is_file());
}

#[test]
fn init_recovery_reminds_on_stderr_and_the_value_follows_the_key_on_stdin() {
    let r = Run::empty();
    let init = r.cmd(&["init", "--recovery"], "");
    ok(&init);
    let key = text(&init.stdout).trim().to_string();
    let err = text(&init.stderr);
    assert!(err.contains("keep the recovery key"), "{err:?}");
    assert!(!err.contains(&key), "the key is on standard error too");

    let with_key = |args: &[&str], stdin: String| {
        let mut full = vec!["--recovery-stdin"];
        full.extend_from_slice(args);
        raw(&r.store, &full, &stdin)
    };
    ok(&with_key(&["put", "A"], format!("{key}\none")));
    assert_eq!(r.get("A"), "one");
    ok(&with_key(&["rotate", "A"], format!("{key}\ntwo")));
    assert_eq!(r.get("A"), "two");
}

#[test]
fn the_previous_generation_is_there_at_once_after_init_with_a_second_wrap() {
    let prev = |r: &Run| Path::new(&r.path("store.json.prev")).exists();

    let plain = Run::new();
    assert!(!prev(&plain), "a passphrase alone is written once");
    plain.put("A", "one");
    assert!(prev(&plain), "the first change leaves one");

    let r = Run::empty();
    ok(&r.cmd(&["init", "--recovery"], ""));
    assert!(prev(&r));
    // The operating system wrap needs no feature on Windows only.
    if cfg!(windows) {
        let r = Run::empty();
        ok(&r.cmd(&["init", "--add-os"], ""));
        assert!(prev(&r));
    }
}

#[test]
fn the_library_accepts_an_empty_value() {
    use secretant::{FileStore, KdfParams, SecretValue, Store};
    let r = Run::empty();
    let pass = SecretValue::from_string(PASS.into());
    let cheap = KdfParams {
        m_kib: 64,
        t: 1,
        p: 1,
    };
    let mut s = FileStore::create_with_params(&r.store, &pass, cheap).unwrap();
    s.put(
        "E",
        SecretValue::from_string(String::new()),
        Default::default(),
    )
    .unwrap();
    assert_eq!(s.get("E").unwrap().expose(), b"");
}

#[test]
fn restore_test_says_the_backup_opens_and_counts_what_it_holds() {
    let r = Run::new();
    r.put("A", "one");
    r.put("A", "two");
    r.put("B", "three");
    let dest = r.path("backup.json");
    ok(&r.cmd(&["backup", &dest], ""));
    assert_eq!(
        lines(ok(&r.cmd(&["restore-test", &dest], ""))),
        ["backup opens: 2 entries, 3 versions"]
    );
}

#[test]
fn the_no_terminal_message_names_the_flag_for_what_is_missing() {
    let r = Run::new();
    let dest = r.path("backup.json");
    ok(&r.cmd(&["backup", &dest], ""));
    let new = r.path("new.json");
    for args in [vec!["export", &new], vec!["import", &dest]] {
        // Nothing unlocks the store: the store's flags.
        refused(
            &raw(&r.store, &args, ""),
            "secretant: no terminal to ask on: use --passphrase-stdin, --passphrase-env, --recovery-stdin or --os",
        );
        // The store is unlocked, so what is missing is the bundle passphrase.
        let o = r.cmd(&args, "");
        assert_eq!(o.status.code(), Some(1));
        assert_eq!(
            text(&o.stderr).trim(),
            "secretant: no terminal to ask on: use --bundle-passphrase-stdin",
            "{args:?}"
        );
    }
    assert!(!Path::new(&new).exists());
}

#[test]
fn import_never_deletes_an_entry_the_bundle_does_not_have() {
    let a = Run::new();
    a.put("SHARED", "theirs");
    let bundle = a.path("bundle.json");
    ok(&a.cmd(
        &["export", &bundle, "--bundle-passphrase-stdin"],
        &format!("{BUNDLE_PASS}\n"),
    ));
    for conflict in ["keep", "replace"] {
        let b = Run::new();
        b.put("SHARED", "mine");
        b.put("ONLY_MINE", "stays");
        ok(&b.cmd(
            &[
                "import",
                &bundle,
                "--bundle-passphrase-stdin",
                "--apply",
                "--conflict",
                conflict,
            ],
            &format!("{BUNDLE_PASS}\n"),
        ));
        assert_eq!(b.get("ONLY_MINE"), "stays", "{conflict}");
    }
}

/// Run the cargo that built this test, in the crate's directory.
fn cargo(args: &[&str]) -> Vec<String> {
    let o = Command::new(env!("CARGO"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    lines(ok(&o))
}

#[test]
fn the_service_guide_is_in_the_crate_package() {
    let files = cargo(&["package", "-p", "secretant", "--list", "--allow-dirty"]);
    assert!(
        files
            .iter()
            .any(|f| f.replace('\\', "/") == "docs/SERVICE-GUIDE.md"),
        "{files:?}"
    );
}

#[test]
fn the_default_dependency_tree_has_the_number_of_packages_the_readme_gives() {
    let count = |target: &str| {
        let tree = cargo(&[
            "tree",
            "--locked",
            "-p",
            "secretant",
            "-e",
            "normal",
            "--prefix",
            "none",
            "--target",
            target,
        ]);
        tree.iter()
            .filter_map(|l| l.split_whitespace().next())
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    let windows = count("x86_64-pc-windows-msvc");
    let linux = count("x86_64-unknown-linux-gnu");
    let mac = count("aarch64-apple-darwin");
    assert_eq!(linux, mac);
    let readme = include_str!("../README.md");
    let want = format!("**{windows} packages** on Windows and **{linux}** on Linux and macOS");
    assert!(readme.contains(&want), "the README should say {want:?}");
}

#[test]
fn the_store_crate_depends_on_nothing_of_the_agent_face() {
    let tree = cargo(&[
        "tree",
        "--locked",
        "-p",
        "secretant",
        "--all-features",
        "-e",
        "normal",
        "--prefix",
        "none",
        "--target",
        "all",
    ]);
    let names: Vec<&str> = tree
        .iter()
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    assert!(
        names.contains(&"serde_json"),
        "the tree was read: {names:?}"
    );
    for agent in [
        "secretant-mcp",
        "auditant",
        "rmcp",
        "user-request",
        "rusqlite",
    ] {
        assert!(
            !names.contains(&agent),
            "{agent} is in the store crate's tree"
        );
    }
}

#[test]
fn a_piped_value_loses_one_final_line_break_and_keeps_the_inner_ones() {
    let r = Run::new();
    r.put("A", "x\ny\n\n");
    assert_eq!(r.get("A"), "x\ny\n");
    r.put("B", "x\r\n");
    assert_eq!(r.get("B"), "x");
}

#[test]
fn zero_days_names_every_entry_as_due() {
    let r = Run::new();
    r.put("A", "one");
    r.put("B", "two");
    let o = Command::new(env!("CARGO_BIN_EXE_secretant"))
        .arg("--store")
        .arg(&r.store)
        .args(["--passphrase-env", "doctor"])
        .env("SECRETANT_PASSPHRASE", PASS)
        .env("SECRETANT_ROTATE_BY_DAYS", "0")
        .output()
        .unwrap();
    let out = text(&ok(&o).stdout);
    assert!(out.contains("warn A: not changed for 0 days"), "{out}");
    assert!(out.contains("warn B: not changed for 0 days"), "{out}");
}

#[test]
fn a_directory_where_the_target_file_goes_plans_update_and_fails_to_apply() {
    let r = Run::new();
    r.put("A", "one");
    let target = r.path("in-the-way");
    std::fs::create_dir(&target).unwrap();
    let manifest = r.path("manifest.json");
    let body = serde_json::json!({"placements": [{"name": "A", "file": target}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let plan = r.cmd(&["deliver", "plan", &manifest], "");
    assert!(
        lines(&plan)[0].starts_with("A update"),
        "{:?}",
        lines(&plan)
    );
    let apply = r.cmd(&["deliver", "apply", &manifest], "");
    assert!(
        lines(&apply)[0].starts_with("A failed"),
        "{:?}",
        lines(&apply)
    );
    assert_eq!(apply.status.code(), Some(1));
}

#[test]
fn a_multi_line_value_plans_create_for_an_env_file_and_fails_to_apply() {
    let r = Run::new();
    r.put("A", "one\ntwo");
    let target = r.path("app.env");
    let manifest = r.path("manifest.json");
    let body = serde_json::json!({"placements": [{"name": "A", "env_file": target, "var": "A"}]});
    std::fs::write(&manifest, body.to_string()).unwrap();
    let plan = r.cmd(&["deliver", "plan", &manifest], "");
    assert!(
        lines(&plan)[0].starts_with("A create"),
        "{:?}",
        lines(&plan)
    );
    let apply = r.cmd(&["deliver", "apply", &manifest], "");
    assert!(
        lines(&apply)[0].starts_with("A failed"),
        "{:?}",
        lines(&apply)
    );
    assert!(!std::path::Path::new(&target).exists());
}
