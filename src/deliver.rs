// SPDX-License-Identifier: MIT OR Apache-2.0
//! Delivery (ROADMAP row 5): place a stored secret where a program reads it,
//! check that it is still there, and say what drifted, never showing a value.
//!
//! Two targets: [`Target::File`] (the value, exactly, in one owner-only file)
//! and [`Target::EnvFile`] (one `VAR=value` line in an owner-only environment
//! file; other lines are kept). Both are derived copies: the store stays the
//! one source of truth.
//!
//! - [`plan`] writes nothing; [`apply`] writes each target atomically (a
//!   private temporary file, then a rename), so a target whose write fails keeps
//!   its old content, never half of the new one.
//! - [`verify`] reports one [`State`] per placement. A report holds the
//!   placement's index and a state, nothing from the value.
//! - The [`Ledger`] records which version of which name was put where. It holds
//!   names, paths and version numbers only, never values.

use crate::store::{Store, StoreError, is_private, write_private_atomic};
use crate::value::SecretValue;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Where a value is placed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The file holds the value and nothing else.
    File(PathBuf),
    /// The file holds `var=value` lines; this placement owns the line for `var`.
    EnvFile {
        /// The environment file.
        path: PathBuf,
        /// The variable name (`[A-Za-z_][A-Za-z0-9_]*`).
        var: String,
    },
}

impl Target {
    /// The file this target writes.
    pub fn path(&self) -> &Path {
        match self {
            Target::File(p) | Target::EnvFile { path: p, .. } => p,
        }
    }

    fn key(&self) -> String {
        match self {
            Target::File(p) => format!("file:{}", p.display()),
            Target::EnvFile { path, var } => format!("env:{}#{var}", path.display()),
        }
    }
}

/// One secret to place at one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    /// The store name.
    pub name: String,
    /// Where it goes.
    pub target: Target,
}

/// Why a delivery step failed. A class only: no name, path or value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum DeliverError {
    /// The store refused (missing name, and so on).
    Store(StoreError),
    /// The target or the ledger could not be read or written. A target that could
    /// not be written was left as it was; one whose ledger record failed already
    /// holds the new value.
    Io,
    /// The target's parent directory does not exist; nothing was written.
    ParentMissing,
    /// The value cannot be written to that kind of target (a line break or a
    /// byte that is not text in an environment file, or a bad variable name).
    Unsupported,
}

impl From<StoreError> for DeliverError {
    fn from(e: StoreError) -> Self {
        DeliverError::Store(e)
    }
}

impl std::fmt::Display for DeliverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DeliverError::Store(e) => e.fmt(f),
            DeliverError::Io => f.write_str("a target or the ledger could not be read or written"),
            DeliverError::ParentMissing => {
                f.write_str("the target's parent directory does not exist")
            }
            DeliverError::Unsupported => f.write_str("the value does not fit that kind of target"),
        }
    }
}

impl std::error::Error for DeliverError {}

/// What a placement's target holds, compared with the store's latest version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum State {
    /// Holds the latest value, and the file is owner-only.
    InSync,
    /// Holds an older version this ledger placed; a new value is waiting.
    Stale,
    /// Holds neither the latest value nor the version the ledger last placed there,
    /// as after a hand edit.
    Drifted,
    /// Differs from the latest, and the version the ledger placed is no longer in the store (the name
    /// was deleted and put again, or an older backup was restored), so the target cannot be compared
    /// with it.
    VersionGone,
    /// Nothing there (no file, or no line for the variable).
    Missing,
    /// Holds the latest value but other users can read the file.
    LoosePerms,
    /// The store or the target could not be read.
    Unreadable,
}

/// One line of a plan: what `apply` would do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Action {
    /// The target is absent; `apply` creates it.
    Create,
    /// The target differs or is loose; `apply` rewrites it.
    Update,
    /// Nothing to do.
    Unchanged,
    /// `apply` would fail: the entry cannot be read from the store, or the target's parent directory
    /// does not exist.
    Blocked,
}

/// Whether a target cannot be written because its parent directory is missing.
/// `plan` and `apply` both ask this, so they agree.
fn parent_missing(path: &Path) -> bool {
    match path.parent() {
        Some(d) if !d.as_os_str().is_empty() => !d.is_dir(),
        _ => false,
    }
}

/// The result of one placement in [`apply`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Outcome {
    /// Index into the placements given.
    pub index: usize,
    /// The version placed, or why not.
    pub result: Result<u32, DeliverError>,
}

#[derive(Serialize, Deserialize, Default)]
struct LedgerFile {
    placed: Vec<Record>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Record {
    name: String,
    target: String,
    version: u32,
}

/// Which version of which name was placed where. Names, paths and numbers only.
pub struct Ledger {
    path: PathBuf,
    file: LedgerFile,
}

impl Ledger {
    /// Open the ledger at `path`; a missing file is an empty ledger.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DeliverError> {
        let path = path.as_ref().to_path_buf();
        let file = match fs::read(&path) {
            Ok(b) => serde_json::from_slice(&b).map_err(|_| DeliverError::Io)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => LedgerFile::default(),
            Err(_) => return Err(DeliverError::Io),
        };
        Ok(Ledger { path, file })
    }

    /// Every placement recorded: `(name, target, version)`. Names, target
    /// descriptions (`file:<path>` or `env:<path>#<VAR>`) and numbers only.
    #[must_use]
    pub fn entries(&self) -> Vec<(String, String, u32)> {
        self.file
            .placed
            .iter()
            .map(|r| (r.name.clone(), r.target.clone(), r.version))
            .collect()
    }

    fn version(&self, p: &Placement) -> Option<u32> {
        self.version_by(&p.name, &p.target.key())
    }

    #[cfg_attr(
        not(feature = "cloudflare"),
        allow(dead_code, reason = "used only by the cloudflare feature")
    )]
    pub(crate) fn version_by(&self, name: &str, key: &str) -> Option<u32> {
        self.file
            .placed
            .iter()
            .find(|r| r.name == name && r.target == key)
            .map(|r| r.version)
    }

    fn record(&mut self, p: &Placement, version: u32) -> Result<(), DeliverError> {
        self.record_by(&p.name, &p.target.key(), version)
    }

    #[cfg_attr(
        not(feature = "cloudflare"),
        allow(dead_code, reason = "used only by the cloudflare feature")
    )]
    pub(crate) fn record_by(
        &mut self,
        name: &str,
        key: &str,
        version: u32,
    ) -> Result<(), DeliverError> {
        let found = self
            .file
            .placed
            .iter()
            .position(|r| r.name == name && r.target == key);
        let before = match found {
            Some(i) => Some(std::mem::replace(&mut self.file.placed[i].version, version)),
            None => {
                self.file.placed.push(Record {
                    name: name.to_string(),
                    target: key.to_string(),
                    version,
                });
                None
            }
        };
        let written = serde_json::to_vec_pretty(&self.file)
            .map_err(|_| DeliverError::Io)
            .and_then(|text| write_private_atomic(&self.path, &text).map_err(|_| DeliverError::Io));
        // What is in memory stays what is in the file.
        if written.is_err() {
            match (found, before) {
                (Some(i), Some(v)) => self.file.placed[i].version = v,
                _ => {
                    self.file.placed.pop();
                }
            }
        }
        written
    }
}

#[cfg_attr(
    not(feature = "cloudflare"),
    allow(dead_code, reason = "used only by the cloudflare feature")
)]
pub(crate) fn valid_var(var: &str) -> bool {
    !var.is_empty()
        && !var.starts_with(|c: char| c.is_ascii_digit())
        && var.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A value fit for one `VAR=value` line.
fn line_safe(v: &[u8]) -> bool {
    std::str::from_utf8(v).is_ok() && !v.iter().any(|b| matches!(b, b'\n' | b'\r' | 0))
}

/// What the target holds for this placement, if anything.
fn current(p: &Placement) -> Result<Option<Zeroizing<Vec<u8>>>, DeliverError> {
    let bytes = match fs::read(p.target.path()) {
        Ok(b) => Zeroizing::new(b),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(DeliverError::Io),
    };
    match &p.target {
        Target::File(_) => Ok(Some(bytes)),
        Target::EnvFile { var, .. } => {
            let prefix = format!("{var}=");
            for line in bytes.split(|b| *b == b'\n') {
                let line = line.strip_suffix(b"\r").unwrap_or(line);
                if let Some(v) = line.strip_prefix(prefix.as_bytes()) {
                    return Ok(Some(Zeroizing::new(v.to_vec())));
                }
            }
            Ok(None)
        }
    }
}

/// The whole new content of the target, with `value` placed.
fn render(p: &Placement, value: &SecretValue) -> Result<Zeroizing<Vec<u8>>, DeliverError> {
    match &p.target {
        Target::File(_) => Ok(Zeroizing::new(value.expose().to_vec())),
        Target::EnvFile { path, var } => {
            if !valid_var(var) || !line_safe(value.expose()) {
                return Err(DeliverError::Unsupported);
            }
            let old = match fs::read(path) {
                Ok(b) => Zeroizing::new(b),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Zeroizing::new(Vec::new()),
                Err(_) => return Err(DeliverError::Io),
            };
            let prefix = format!("{var}=");
            let mut out = Zeroizing::new(Vec::new());
            let mut replaced = false;
            let mut lines: Vec<&[u8]> = old.split(|b| *b == b'\n').collect();
            if lines.last() == Some(&&b""[..]) {
                lines.pop();
            }
            for line in lines {
                let bare = line.strip_suffix(b"\r").unwrap_or(line);
                if bare.starts_with(prefix.as_bytes()) {
                    if !replaced {
                        out.extend_from_slice(prefix.as_bytes());
                        out.extend_from_slice(value.expose());
                        out.push(b'\n');
                        replaced = true;
                    }
                } else {
                    out.extend_from_slice(line);
                    out.push(b'\n');
                }
            }
            if !replaced {
                out.extend_from_slice(prefix.as_bytes());
                out.extend_from_slice(value.expose());
                out.push(b'\n');
            }
            Ok(out)
        }
    }
}

fn state_of(store: &dyn Store, ledger: &Ledger, p: &Placement) -> State {
    let Ok(info) = store.describe(&p.name) else {
        return State::Unreadable;
    };
    let Ok(latest) = store.get(&p.name) else {
        return State::Unreadable;
    };
    let held = match current(p) {
        Ok(Some(v)) => v,
        Ok(None) => return State::Missing,
        Err(_) => return State::Unreadable,
    };
    if held.as_slice() == latest.expose() {
        return if is_private(p.target.path()) {
            State::InSync
        } else {
            State::LoosePerms
        };
    }
    // Different from the latest: an older version we placed, or a hand edit.
    let Some(v) = ledger.version(p) else {
        return State::Drifted;
    };
    match store.get_version(&p.name, v) {
        Ok(old) if v < info.latest && held.as_slice() == old.expose() => State::Stale,
        Ok(_) => State::Drifted,
        Err(StoreError::NotFound) => State::VersionGone,
        Err(_) => State::Unreadable,
    }
}

/// What `apply` would do for each placement. Reads the store and the targets;
/// writes nothing.
pub fn plan(store: &dyn Store, ledger: &Ledger, placements: &[Placement]) -> Vec<(usize, Action)> {
    placements
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let a = match state_of(store, ledger, p) {
                State::InSync => Action::Unchanged,
                _ if store.describe(&p.name).is_err() || store.get(&p.name).is_err() => {
                    Action::Blocked
                }
                _ if parent_missing(p.target.path()) => Action::Blocked,
                State::Missing => Action::Create,
                _ => Action::Update,
            };
            (i, a)
        })
        .collect()
}

/// Place the latest value of each name at its target. Each target is written
/// atomically and the ledger is updated only after it succeeds, so a target that
/// cannot be written stays as it was (never half-rotated) and the others
/// proceed. If the target is written but the ledger cannot be, the placement
/// reports [`DeliverError::Io`] and the target holds the new value.
pub fn apply(store: &dyn Store, ledger: &mut Ledger, placements: &[Placement]) -> Vec<Outcome> {
    placements
        .iter()
        .enumerate()
        .map(|(index, p)| {
            let result = (|| {
                let info = store.describe(&p.name)?;
                let value = store.get(&p.name)?;
                let content = render(p, &value)?;
                if parent_missing(p.target.path()) {
                    return Err(DeliverError::ParentMissing);
                }
                write_private_atomic(p.target.path(), &content).map_err(|_| DeliverError::Io)?;
                ledger.record(p, info.latest)?;
                Ok(info.latest)
            })();
            Outcome { index, result }
        })
        .collect()
}

/// One state per placement, in order. Never carries a value.
pub fn verify(store: &dyn Store, ledger: &Ledger, placements: &[Placement]) -> Vec<(usize, State)> {
    placements
        .iter()
        .enumerate()
        .map(|(i, p)| (i, state_of(store, ledger, p)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{FileStore, KdfParams};
    use std::collections::BTreeMap;

    const FAST: KdfParams = KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };
    const V1: &str = "CANARY-deliver-v1-4d8e21";
    const V2: &str = "CANARY-deliver-v2-b07c93";
    const NAME: &str = "db_url";

    struct Rig {
        dir: tempfile::TempDir,
        store: FileStore,
    }

    fn rig() -> Rig {
        let dir = tempfile::tempdir().unwrap();
        let pw = SecretValue::from_string("pw".into());
        let mut store =
            FileStore::create_with_params(dir.path().join("s.secretant"), &pw, FAST).unwrap();
        store
            .put(NAME, SecretValue::from_string(V1.into()), BTreeMap::new())
            .unwrap();
        Rig { dir, store }
    }

    impl Rig {
        fn ledger(&self) -> Ledger {
            Ledger::open(self.dir.path().join("ledger.json")).unwrap()
        }
        fn file(&self) -> Placement {
            Placement {
                name: NAME.into(),
                target: Target::File(self.dir.path().join("out.secret")),
            }
        }
        fn env(&self) -> Placement {
            Placement {
                name: NAME.into(),
                target: Target::EnvFile {
                    path: self.dir.path().join("app.env"),
                    var: "DATABASE_URL".into(),
                },
            }
        }
        fn rotate(&mut self, v: &str) {
            self.store
                .put(NAME, SecretValue::from_string(v.into()), BTreeMap::new())
                .unwrap();
        }
    }

    #[test]
    fn plan_then_apply_then_in_sync() {
        let r = rig();
        let ps = [r.file(), r.env()];
        let mut l = r.ledger();
        assert_eq!(
            plan(&r.store, &l, &ps),
            vec![(0, Action::Create), (1, Action::Create)]
        );
        // plan wrote nothing
        assert!(!r.dir.path().join("out.secret").exists());
        let out = apply(&r.store, &mut l, &ps);
        assert!(out.iter().all(|o| o.result == Ok(1)));
        assert_eq!(
            verify(&r.store, &l, &ps),
            vec![(0, State::InSync), (1, State::InSync)]
        );
        assert_eq!(
            fs::read(r.dir.path().join("out.secret")).unwrap(),
            V1.as_bytes()
        );
        assert_eq!(
            fs::read_to_string(r.dir.path().join("app.env")).unwrap(),
            format!("DATABASE_URL={V1}\n")
        );
        assert_eq!(plan(&r.store, &l, &ps)[0].1, Action::Unchanged);
    }

    #[test]
    fn each_error_class_has_its_own_fixed_sentence() {
        assert_eq!(
            DeliverError::Io.to_string(),
            "a target or the ledger could not be read or written"
        );
        assert_eq!(
            DeliverError::ParentMissing.to_string(),
            "the target's parent directory does not exist"
        );
        assert_eq!(
            DeliverError::Unsupported.to_string(),
            "the value does not fit that kind of target"
        );
    }

    #[test]
    fn a_bare_file_name_has_no_parent_directory_to_miss() {
        let r = rig();
        let bare = Placement {
            name: NAME.into(),
            target: Target::File(PathBuf::from("secretant-bare-name-never-written.out")),
        };
        assert_eq!(
            plan(&r.store, &r.ledger(), &[bare])[0].1,
            Action::Create,
            "a path with no directory part is not blocked"
        );
    }

    #[test]
    fn a_directory_in_place_of_a_file_is_an_error_never_taken_for_absence() {
        let r = rig();
        let dir_as_ledger = r.dir.path().join("a-directory");
        fs::create_dir(&dir_as_ledger).unwrap();
        assert!(matches!(
            Ledger::open(&dir_as_ledger),
            Err(DeliverError::Io)
        ));
        let file_target = Placement {
            name: NAME.into(),
            target: Target::File(dir_as_ledger.clone()),
        };
        let env_target = Placement {
            name: NAME.into(),
            target: Target::EnvFile {
                path: dir_as_ledger,
                var: "DATABASE_URL".into(),
            },
        };
        let l = r.ledger();
        assert_eq!(
            verify(&r.store, &l, &[file_target, env_target.clone()]),
            vec![(0, State::Unreadable), (1, State::Unreadable)]
        );
        let mut l = r.ledger();
        assert_eq!(
            apply(&r.store, &mut l, &[env_target])[0].result,
            Err(DeliverError::Io)
        );
    }

    #[test]
    fn the_ledger_reports_and_updates_what_was_placed() {
        let mut r = rig();
        let (f, e) = (r.file(), r.env());
        let mut l = r.ledger();
        assert!(l.entries().is_empty());
        assert_eq!(l.version(&f), None);
        apply(&r.store, &mut l, &[f.clone(), e.clone()]);
        assert_eq!(
            l.entries(),
            vec![
                (NAME.to_string(), f.target.key(), 1),
                (NAME.to_string(), e.target.key(), 1)
            ]
        );
        assert_eq!(l.version(&f), Some(1));
        // A lookup needs both the name and the target to match.
        assert_eq!(l.version_by(NAME, "file:somewhere-else"), None);
        assert_eq!(l.version_by("other_name", &f.target.key()), None);
        // Placing a newer version updates the same record, never adds one.
        r.rotate(V2);
        apply(&r.store, &mut l, &[f.clone(), e]);
        assert_eq!(l.entries().len(), 2);
        assert_eq!(l.version(&f), Some(2));
        // The record is on disk: a reopened ledger agrees.
        assert_eq!(Ledger::open(&l.path).unwrap().entries(), l.entries());
    }

    #[test]
    fn a_variable_name_must_be_a_plain_identifier() {
        for ok in ["A", "DATABASE_URL", "_x", "a1", "X_9"] {
            assert!(valid_var(ok), "{ok}");
        }
        for bad in ["", "1A", "A-B", "A B", "A=B", "A.B"] {
            assert!(!valid_var(bad), "{bad:?}");
        }
    }

    #[test]
    fn plan_and_apply_agree_when_the_parent_directory_is_missing() {
        let r = rig();
        let missing = Placement {
            name: NAME.into(),
            target: Target::File(r.dir.path().join("no-such-dir").join("out.secret")),
        };
        let ok = r.file();
        let ps = [missing, ok];
        let mut l = r.ledger();
        // The plan says the first would fail, never "create" ...
        assert_eq!(
            plan(&r.store, &l, &ps),
            vec![(0, Action::Blocked), (1, Action::Create)]
        );
        // ... and apply agrees: the first fails with the named cause, the second is placed.
        let out = apply(&r.store, &mut l, &ps);
        assert_eq!(out[0].result, Err(DeliverError::ParentMissing));
        assert_eq!(out[1].result, Ok(1));
        assert!(!r.dir.path().join("no-such-dir").exists());
        // Once the directory exists, plan and apply agree the other way.
        fs::create_dir(r.dir.path().join("no-such-dir")).unwrap();
        assert_eq!(plan(&r.store, &l, &ps)[0].1, Action::Create);
        assert_eq!(apply(&r.store, &mut l, &ps)[0].result, Ok(1));
    }

    #[test]
    fn plan_says_blocked_when_the_entry_describes_but_cannot_be_read() {
        struct NoRead(FileStore);
        impl Store for NoRead {
            fn put(
                &mut self,
                name: &str,
                value: SecretValue,
                metadata: BTreeMap<String, String>,
            ) -> Result<u32, StoreError> {
                self.0.put(name, value, metadata)
            }
            fn get(&self, _: &str) -> Result<SecretValue, StoreError> {
                Err(StoreError::NotFound)
            }
            fn get_version(&self, name: &str, version: u32) -> Result<SecretValue, StoreError> {
                self.0.get_version(name, version)
            }
            fn list(&self) -> Vec<String> {
                self.0.list()
            }
            fn describe(&self, name: &str) -> Result<crate::store::EntryInfo, StoreError> {
                self.0.describe(name)
            }
        }
        let r = rig();
        let ps = [r.file()];
        let l = r.ledger();
        let store = NoRead(r.store);
        assert_eq!(plan(&store, &l, &ps), vec![(0, Action::Blocked)]);
    }

    #[test]
    fn delivered_files_are_owner_only_and_loosening_is_reported() {
        let r = rig();
        let ps = [r.file()];
        let mut l = r.ledger();
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        let path = r.dir.path().join("out.secret");
        assert!(is_private(&path), "a delivered file must be owner-only");
        // loosen it by hand
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        }
        #[cfg(windows)]
        {
            let ok = std::process::Command::new("icacls")
                .arg(&path)
                .args(["/grant", "*S-1-1-0:R"])
                .output()
                .unwrap()
                .status
                .success();
            assert!(ok);
        }
        assert_eq!(verify(&r.store, &l, &ps), vec![(0, State::LoosePerms)]);
        // apply repairs it
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        assert_eq!(verify(&r.store, &l, &ps), vec![(0, State::InSync)]);
    }

    #[test]
    fn rotation_makes_targets_stale_then_apply_updates() {
        let mut r = rig();
        let ps = [r.file(), r.env()];
        let mut l = r.ledger();
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        r.rotate(V2);
        assert_eq!(
            verify(&r.store, &l, &ps),
            vec![(0, State::Stale), (1, State::Stale)]
        );
        assert_eq!(plan(&r.store, &l, &ps)[0].1, Action::Update);
        let out = apply(&r.store, &mut l, &ps);
        assert!(out.iter().all(|o| o.result == Ok(2)));
        assert_eq!(
            verify(&r.store, &l, &ps),
            vec![(0, State::InSync), (1, State::InSync)]
        );
    }

    #[test]
    fn a_hand_edit_is_drift_and_the_report_has_no_value() {
        let r = rig();
        let ps = [r.file(), r.env()];
        let mut l = r.ledger();
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        fs::write(r.dir.path().join("out.secret"), b"edited by hand").unwrap();
        fs::write(r.dir.path().join("app.env"), b"DATABASE_URL=other\n").unwrap();
        let rep = verify(&r.store, &l, &ps);
        assert_eq!(rep, vec![(0, State::Drifted), (1, State::Drifted)]);
        let shown = format!("{rep:?} {:?}", plan(&r.store, &l, &ps));
        assert!(
            !shown.contains(V1) && !shown.contains("edited by hand") && !shown.contains("other")
        );
        // a deleted file and a deleted line are Missing
        fs::remove_file(r.dir.path().join("out.secret")).unwrap();
        fs::write(r.dir.path().join("app.env"), b"OTHER=1\n").unwrap();
        assert_eq!(
            verify(&r.store, &l, &ps),
            vec![(0, State::Missing), (1, State::Missing)]
        );
    }

    #[test]
    fn a_failed_target_stays_stale_and_the_rest_proceed() {
        let mut r = rig();
        let ps = [r.file(), r.env()];
        let mut l = r.ledger();
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        r.rotate(V2);
        // Block the first target's temporary file with a directory.
        let block = r.dir.path().join("out.secret.tmp");
        fs::create_dir(&block).unwrap();
        let out = apply(&r.store, &mut l, &ps);
        assert_eq!(out[0].result, Err(DeliverError::Io));
        assert_eq!(out[1].result, Ok(2));
        // The failed target holds the OLD value whole: never half-rotated.
        assert_eq!(
            fs::read(r.dir.path().join("out.secret")).unwrap(),
            V1.as_bytes()
        );
        assert_eq!(
            verify(&r.store, &l, &ps),
            vec![(0, State::Stale), (1, State::InSync)]
        );
        // The error text names no path or value.
        let text = out[0].result.unwrap_err().to_string();
        assert!(!text.contains("out.secret") && !text.contains(V1));
        // Clear the block; the next apply completes it.
        fs::remove_dir(&block).unwrap();
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        assert_eq!(verify(&r.store, &l, &ps)[0].1, State::InSync);
    }

    #[test]
    fn env_file_keeps_other_lines_and_refuses_unsafe_values() {
        let mut r = rig();
        let ps = [r.env()];
        let path = r.dir.path().join("app.env");
        fs::write(&path, "A=1\nDATABASE_URL=old\nB=2\n").unwrap();
        let mut l = r.ledger();
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("A=1\nDATABASE_URL={V1}\nB=2\n")
        );
        // a value with a line break cannot be one line
        r.store
            .put(
                NAME,
                SecretValue::from_string("a\nb".into()),
                BTreeMap::new(),
            )
            .unwrap();
        let out = apply(&r.store, &mut l, &ps);
        assert_eq!(out[0].result, Err(DeliverError::Unsupported));
        assert!(
            fs::read_to_string(&path).unwrap().contains(V1),
            "a refused write must change nothing"
        );
        // a bad variable name is refused
        let bad = Placement {
            name: NAME.into(),
            target: Target::EnvFile {
                path,
                var: "1 BAD".into(),
            },
        };
        assert_eq!(
            apply(&r.store, &mut l, &[bad])[0].result,
            Err(DeliverError::Unsupported)
        );
    }

    #[test]
    fn a_missing_name_is_a_store_error_and_the_ledger_holds_no_value() {
        let r = rig();
        let mut l = r.ledger();
        let p = Placement {
            name: "nope".into(),
            target: Target::File(r.dir.path().join("x")),
        };
        let out = apply(&r.store, &mut l, std::slice::from_ref(&p));
        assert_eq!(
            out[0].result,
            Err(DeliverError::Store(StoreError::NotFound))
        );
        assert_eq!(verify(&r.store, &l, &[p])[0].1, State::Unreadable);
        // the ledger after a real placement names the name, path and number, not the value
        let ps = [r.file()];
        assert!(
            apply(&r.store, &mut l, &ps)
                .iter()
                .all(|o| o.result.is_ok())
        );
        let ledger_text = fs::read_to_string(r.dir.path().join("ledger.json")).unwrap();
        assert!(ledger_text.contains(NAME) && !ledger_text.contains(V1));
    }
}
