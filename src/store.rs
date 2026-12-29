// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `Store` trait and the local encrypted file store (`FileStore`).
//!
//! File format 1 (JSON, so a person can see what is in it and that nothing is
//! readable): a random 256-bit *data key* encrypts all entries with
//! XChaCha20-Poly1305; the data key is wrapped by a passphrase wrap (key derived
//! with Argon2id). The wrap list holds more than one wrap, so later slices add
//! recovery-key and OS-bound wraps without a format change.
//!
//! Errors carry a class and never any store text, name or value.
//!
//! Limit stated once: the wipe of secret bytes is best effort. The decrypted
//! payload and the hex text it passes through are wiped when dropped, but the
//! allocator may have moved them first.

use crate::value::SecretValue;
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

const FORMAT: u32 = 1;
/// Written only while the payload holds a record of a deleted name, so a reader from before deletion
/// refuses the file instead of ignoring the record and dropping it on its next save.
const FORMAT_DELETED: u32 = 2;
const AAD_DATA: &[u8] = b"secretant-1-data";
const AAD_WRAP: &[u8] = b"secretant-1-wrap";
const KEY_LEN: usize = 32;
const NONCE_LEN: usize = 24;
const SALT_LEN: usize = 16;

/// Why an operation failed. Never carries a name, a value or file text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreError {
    /// No entry with that name.
    NotFound,
    /// The passphrase did not open the store (or the wrap was altered: the
    /// cipher cannot tell the two apart).
    WrongPassphrase,
    /// The file is not a valid store or was altered; nothing was returned.
    Corrupt,
    /// The file declares a format this version does not read.
    UnsupportedFormat,
    /// The recovery key did not open the store (or is not a recovery key).
    WrongRecoveryKey,
    /// The OS-bound wrap did not open the store: none present, a different
    /// user or machine, or this platform has no such wrap.
    OsWrapFailed,
    /// `create` found a file already there.
    AlreadyExists,
    /// `open` found no file.
    NoSuchStore,
    /// An import would overwrite names already in the store and no choice was made.
    Conflict,
    /// An empty passphrase was given to protect a store: it protects nothing.
    EmptyPassphrase,
    /// The passphrase already opens the store, so adding it as another holder adds nothing.
    DuplicateWrap,
    /// The last way to open the store cannot be removed: nothing could open it afterwards.
    LastWrap,
    /// The name is empty or has a control character.
    BadName,
    /// The operating system refused a file operation.
    Io,
    /// The store file was changed by something else since this handle read or wrote it, so this handle's
    /// copy is out of date. Nothing was written; open the store again and repeat the change.
    Changed,
    /// This kind of store cannot do what was asked (a `Store` that has no delete).
    Unsupported,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            StoreError::NotFound => "no such entry; list the names to see what is there",
            StoreError::WrongPassphrase => "the passphrase did not open the store; check it, or use the recovery key",
            StoreError::Corrupt => "the store file is damaged or was altered; restore a backup",
            StoreError::UnsupportedFormat => "the store file has a format this version cannot read; use a newer version of SecretAnt",
            StoreError::WrongRecoveryKey => "the recovery key did not open the store; check it is typed exactly as it was shown",
            StoreError::OsWrapFailed => {
                "the operating system could not open the store for this user; sign in as the user who created it, or use the passphrase"
            }
            StoreError::AlreadyExists => "a store already exists at that path; choose another path, or open that one",
            StoreError::NoSuchStore => "no store at that path; check the path, or create one with init",
            StoreError::Conflict => {
                "the import would overwrite existing names; choose to keep or replace them"
            }
            StoreError::EmptyPassphrase => "an empty passphrase is not allowed; choose a passphrase",
            StoreError::DuplicateWrap => "that passphrase already opens the store; choose a different one",
            StoreError::LastWrap => "the last way to open the store cannot be removed; add another way first",
            StoreError::BadName => "the name is empty or contains a control character; use printable characters",
            StoreError::Io => "a file operation failed; check the path and its permissions",
            StoreError::Changed => "the store file was changed by another program since it was opened; open it again and repeat the change",
            StoreError::Unsupported => "this store does not support that operation",
        })
    }
}

impl std::error::Error for StoreError {}

/// Non-secret facts about an entry. Never includes a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryInfo {
    /// Latest version number (the first put is version 1).
    pub latest: u32,
    /// How many versions are kept.
    pub versions: u32,
    /// When the latest version was written, seconds since the Unix epoch.
    pub updated_unix: u64,
    /// Non-secret metadata of the latest version. Callers must not put secrets here.
    pub metadata: BTreeMap<String, String>,
}

/// What an application can do with a store.
pub trait Store {
    /// Add a new version of `name` (creating the entry on first use). Returns the
    /// version number. `metadata` is stored in the clear inside the encrypted
    /// payload and shown by `describe`; it must not hold a secret.
    fn put(
        &mut self,
        name: &str,
        value: SecretValue,
        metadata: BTreeMap<String, String>,
    ) -> Result<u32, StoreError>;
    /// The latest value of `name`.
    fn get(&self, name: &str) -> Result<SecretValue, StoreError>;
    /// A given version's value.
    fn get_version(&self, name: &str, version: u32) -> Result<SecretValue, StoreError>;
    /// Every name, sorted.
    fn list(&self) -> Vec<String>;
    /// Non-secret facts about `name`.
    fn describe(&self, name: &str) -> Result<EntryInfo, StoreError>;
    /// Remove the entry `name` with all its versions and return the last version number it had. The
    /// number is kept (with no value) so a later `put` of the name continues after it. A store that cannot
    /// delete returns [`StoreError::Unsupported`] (the default).
    fn delete(&mut self, name: &str) -> Result<u32, StoreError> {
        let _ = name;
        Err(StoreError::Unsupported)
    }
}

/// What to do with a name that is in both the store and an import.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ImportConflict {
    /// Stop before writing anything.
    Refuse,
    /// Leave the store's entry as it is.
    Keep,
    /// Add the bundle's latest value as a new version (nothing is deleted).
    Replace,
}

/// One line of an import plan. A name, never a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportItem {
    /// The entry name.
    pub name: String,
    /// The store already has this name.
    pub exists: bool,
    /// How many versions the bundle holds for it.
    pub versions: u32,
}

/// What an import did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ImportReport {
    /// Names added: with all their versions, or, for a name deleted here, with one
    /// new version.
    pub added: u32,
    /// Names whose latest value was added as a new version.
    pub replaced: u32,
    /// Names left as they were.
    pub kept: u32,
}

/// The plain, unencrypted header of a store file: no secret is in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspection {
    /// The file format number.
    pub format: u32,
    /// Each wrap's kind and, for a passphrase wrap, its Argon2id cost.
    pub wraps: Vec<(String, Option<KdfParams>)>,
}

/// Argon2id cost parameters, recorded in the file so a later version can raise them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct KdfParams {
    /// Memory in KiB.
    pub m_kib: u32,
    /// Passes.
    pub t: u32,
    /// Lanes.
    pub p: u32,
}

impl Default for KdfParams {
    /// 64 MiB, 3 passes, 1 lane: above the OWASP floor for Argon2id.
    fn default() -> Self {
        Self {
            m_kib: 64 * 1024,
            t: 3,
            p: 1,
        }
    }
}

impl KdfParams {
    // A file may ask for costs; refuse absurd ones so a hostile file cannot
    // make `open` exhaust memory or run for hours.
    fn acceptable(&self) -> bool {
        self.p >= 1
            && self.p <= 16
            && self.t >= 1
            && self.t <= 20
            && self.m_kib >= 8 * self.p
            && self.m_kib <= 1024 * 1024
    }
}

// ---- hex ----

fn to_hex(bytes: &[u8]) -> String {
    const D: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(D[(b >> 4) as usize] as char);
        s.push(D[(b & 15) as usize] as char);
    }
    s
}

fn from_hex(text: &str) -> Option<Vec<u8>> {
    let t = text.as_bytes();
    if !t.len().is_multiple_of(2) {
        return None;
    }
    let nib = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    t.chunks(2)
        .map(|p| Some(nib(p[0])? << 4 | nib(p[1])?))
        .collect()
}

mod hexbytes {
    use super::{from_hex, to_hex};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    use zeroize::Zeroizing;

    pub fn serialize<S: Serializer>(v: &Zeroizing<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        let text = Zeroizing::new(to_hex(v));
        s.serialize_str(&text)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Zeroizing<Vec<u8>>, D::Error> {
        let text = Zeroizing::new(String::deserialize(d)?);
        from_hex(&text)
            .map(Zeroizing::new)
            .ok_or_else(|| D::Error::custom("bad hex"))
    }
}

// ---- payload (what is encrypted) ----

#[derive(Serialize, Deserialize)]
struct Version {
    v: u32,
    at: u64,
    #[serde(with = "hexbytes")]
    value: Zeroizing<Vec<u8>>,
    meta: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Default)]
struct Contents {
    entries: BTreeMap<String, Vec<Version>>,
    /// Names that were deleted: the last version number and when. No value. Never pruned. Left out of the
    /// file while empty, so a store that never deleted anything is byte-for-byte what it was.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    deleted: BTreeMap<String, Gone>,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Gone {
    last_v: u32,
    at: u64,
}

/// A deleted entry: its name, the last version it had and when it was deleted. Never a value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tombstone {
    /// The name that was deleted.
    pub name: String,
    /// The last version number the entry had; a later `put` of the name continues after it.
    pub last_version: u32,
    /// When it was deleted, in seconds since the Unix epoch.
    pub at: u64,
}

// ---- file (what is on disk) ----

/// One way to unlock the data key. `kind` is "passphrase" (Argon2id key seals the
/// data key), "recovery" (a random 256-bit key seals it) or "os-dpapi" (Windows
/// DPAPI seals it for this user; `wrapped` is the DPAPI blob).
#[derive(Clone, Serialize, Deserialize)]
struct Wrap {
    kind: String,
    #[serde(default)]
    salt: String,
    #[serde(default)]
    kdf: Option<KdfParams>,
    #[serde(default)]
    nonce: String,
    wrapped: String,
}

#[derive(Serialize, Deserialize)]
struct FileImage {
    format: u32,
    wraps: Vec<Wrap>,
    nonce: String,
    ciphertext: String,
}

fn random<const N: usize>() -> Result<[u8; N], StoreError> {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).map_err(|_| StoreError::Io)?;
    Ok(b)
}

fn derive(
    passphrase: &SecretValue,
    salt: &[u8],
    p: &KdfParams,
) -> Result<Zeroizing<[u8; KEY_LEN]>, StoreError> {
    let params =
        argon2::Params::new(p.m_kib, p.t, p.p, Some(KEY_LEN)).map_err(|_| StoreError::Corrupt)?;
    let a = argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params);
    let mut out = Zeroizing::new([0u8; KEY_LEN]);
    a.hash_password_into(passphrase.expose(), salt, out.as_mut())
        .map_err(|_| StoreError::Corrupt)?;
    Ok(out)
}

fn seal(key: &[u8], nonce: &[u8], aad: &[u8], plain: &[u8]) -> Result<Vec<u8>, StoreError> {
    let c = XChaCha20Poly1305::new_from_slice(key).map_err(|_| StoreError::Corrupt)?;
    let n = XNonce::try_from(nonce).map_err(|_| StoreError::Corrupt)?;
    c.encrypt(&n, Payload { msg: plain, aad })
        .map_err(|_| StoreError::Corrupt)
}

fn unseal(key: &[u8], nonce: &[u8], aad: &[u8], sealed: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
    let c = XChaCha20Poly1305::new_from_slice(key).ok()?;
    let n = XNonce::try_from(nonce).ok()?;
    c.decrypt(&n, Payload { msg: sealed, aad })
        .ok()
        .map(Zeroizing::new)
}

/// Whether this build can make and open an OS-bound wrap: Windows always; macOS
/// and Linux when the `os-keystore` feature is on.
pub const OS_WRAP_SUPPORTED: bool = cfg!(any(
    windows,
    all(
        feature = "os-keystore",
        any(target_os = "macos", target_os = "linux")
    )
));

/// What opens a store.
pub enum Unlock<'a> {
    /// The person's passphrase.
    Passphrase(&'a SecretValue),
    /// The recovery key text shown once at creation.
    Recovery(&'a SecretValue),
    /// The operating system, as the same user on the same machine (see [`FileStore::add_os_wrap`]).
    Os,
}

impl Unlock<'_> {
    fn failure(&self) -> StoreError {
        match self {
            Unlock::Passphrase(_) => StoreError::WrongPassphrase,
            Unlock::Recovery(_) => StoreError::WrongRecoveryKey,
            Unlock::Os => StoreError::OsWrapFailed,
        }
    }
}

fn data_key_from(k: &[u8]) -> Option<Zeroizing<[u8; KEY_LEN]>> {
    if k.len() != KEY_LEN {
        return None;
    }
    let mut arr = Zeroizing::new([0u8; KEY_LEN]);
    arr.copy_from_slice(k);
    Some(arr)
}

/// Try one wrap with the offered unlock. `Ok(None)` means "not this wrap, or the
/// key did not fit"; `Err` means the file itself is damaged.
/// A passphrase wrap of `data_key`: its own random salt and nonce, so two
/// holders with the same passphrase would still have different wraps.
fn passphrase_wrap(
    passphrase: &SecretValue,
    data_key: &[u8; KEY_LEN],
    kdf: KdfParams,
) -> Result<Wrap, StoreError> {
    let salt = random::<SALT_LEN>()?;
    let nonce = random::<NONCE_LEN>()?;
    let wrap_key = derive(passphrase, &salt, &kdf)?;
    let wrapped = seal(wrap_key.as_ref(), &nonce, AAD_WRAP, data_key)?;
    Ok(Wrap {
        kind: "passphrase".into(),
        salt: to_hex(&salt),
        kdf: Some(kdf),
        nonce: to_hex(&nonce),
        wrapped: to_hex(&wrapped),
    })
}

fn try_wrap(w: &Wrap, unlock: &Unlock<'_>) -> Result<Option<Zeroizing<[u8; KEY_LEN]>>, StoreError> {
    match (w.kind.as_str(), unlock) {
        ("passphrase", Unlock::Passphrase(pass)) => {
            let Some(kdf) = w.kdf.filter(KdfParams::acceptable) else {
                return Ok(None);
            };
            let (Some(salt), Some(nonce), Some(wrapped)) =
                (from_hex(&w.salt), from_hex(&w.nonce), from_hex(&w.wrapped))
            else {
                return Err(StoreError::Corrupt);
            };
            let wk = derive(pass, &salt, &kdf)?;
            Ok(unseal(wk.as_ref(), &nonce, AAD_WRAP, &wrapped).and_then(|k| data_key_from(&k)))
        }
        ("recovery", Unlock::Recovery(text)) => {
            let Some(key) = parse_recovery(text) else {
                return Ok(None);
            };
            let (Some(nonce), Some(wrapped)) = (from_hex(&w.nonce), from_hex(&w.wrapped)) else {
                return Err(StoreError::Corrupt);
            };
            Ok(unseal(key.as_ref(), &nonce, AAD_WRAP, &wrapped).and_then(|k| data_key_from(&k)))
        }
        ("os-dpapi" | "os-keystore", Unlock::Os) => {
            let Some(blob) = from_hex(&w.wrapped) else {
                return Err(StoreError::Corrupt);
            };
            Ok(os::unprotect(&blob).and_then(|k| data_key_from(&k)))
        }
        #[cfg(all(feature = "os-keystore", target_os = "linux"))]
        ("os-systemd-creds", Unlock::Os) => {
            let Some(blob) = from_hex(&w.wrapped) else {
                return Err(StoreError::Corrupt);
            };
            Ok(os::systemd_creds::unprotect(&blob).and_then(|k| data_key_from(&k)))
        }
        _ => Ok(None),
    }
}

/// Recovery key text: 64 hex digits in groups of 8 joined by `-`.
fn format_recovery(key: &[u8]) -> String {
    to_hex(key)
        .as_bytes()
        .chunks(8)
        .map(|c| std::str::from_utf8(c).unwrap_or(""))
        .collect::<Vec<_>>()
        .join("-")
}

fn parse_recovery(text: &SecretValue) -> Option<Zeroizing<Vec<u8>>> {
    let raw = std::str::from_utf8(text.expose()).ok()?;
    let compact: Zeroizing<String> = Zeroizing::new(
        raw.chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| c.to_ascii_lowercase())
            .collect(),
    );
    from_hex(&compact)
        .filter(|k| k.len() == KEY_LEN)
        .map(Zeroizing::new)
}

/// Create a file only its owner can read: `0600` on Unix; on Windows the ACL is
/// reduced to the current user right after creation (see `os::restrict`).
fn create_private(path: &Path) -> Result<fs::File, StoreError> {
    #[cfg(unix)]
    let f = {
        use std::os::unix::fs::OpenOptionsExt;
        fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
    };
    #[cfg(not(unix))]
    let f = fs::File::create(path);
    let f = f.map_err(|_| StoreError::Io)?;
    os::restrict(path)?;
    Ok(f)
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn check_name(name: &str) -> Result<(), StoreError> {
    if name.is_empty() || name.chars().any(|c| c.is_control()) {
        Err(StoreError::BadName)
    } else {
        Ok(())
    }
}

/// The local encrypted store: one file, opened with a passphrase.
pub struct FileStore {
    path: PathBuf,
    data_key: Zeroizing<[u8; KEY_LEN]>,
    wraps: Vec<Wrap>,
    payload: Contents,
    /// The nonce of the file image this handle last read or wrote (each save draws a fresh one), so a
    /// save can tell the file was replaced by another writer in between. Not secret.
    generation: String,
}

impl fmt::Debug for FileStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileStore(<redacted>)")
    }
}

impl FileStore {
    /// Create a new, empty store at `path` with a passphrase wrap. Refuses to
    /// overwrite an existing file.
    pub fn create(path: impl AsRef<Path>, passphrase: &SecretValue) -> Result<Self, StoreError> {
        Self::create_with_params(path, passphrase, KdfParams::default())
    }

    /// As [`FileStore::create`] with explicit Argon2id costs.
    pub fn create_with_params(
        path: impl AsRef<Path>,
        passphrase: &SecretValue,
        kdf: KdfParams,
    ) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        if passphrase.is_empty() {
            return Err(StoreError::EmptyPassphrase);
        }
        if path.exists() {
            return Err(StoreError::AlreadyExists);
        }
        if !kdf.acceptable() {
            return Err(StoreError::Corrupt);
        }
        let data_key = Zeroizing::new(random::<KEY_LEN>()?);
        let wrap = passphrase_wrap(passphrase, &data_key, kdf)?;
        let mut store = Self {
            path,
            data_key,
            wraps: vec![wrap],
            payload: Contents::default(),
            generation: String::new(),
        };
        store.save()?;
        Ok(store)
    }

    /// Open an existing store with its passphrase.
    pub fn open(path: impl AsRef<Path>, passphrase: &SecretValue) -> Result<Self, StoreError> {
        Self::open_with(path, Unlock::Passphrase(passphrase))
    }

    /// Open an existing store with any one of its wraps. Several wraps open the
    /// same data key, so losing one does not lose the store.
    pub fn open_with(path: impl AsRef<Path>, unlock: Unlock<'_>) -> Result<Self, StoreError> {
        let path = path.as_ref().to_path_buf();
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(StoreError::NoSuchStore);
            }
            Err(_) => return Err(StoreError::Io),
        };
        let image: FileImage = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if image.format != FORMAT && image.format != FORMAT_DELETED {
            return Err(StoreError::UnsupportedFormat);
        }
        let mut data_key: Option<Zeroizing<[u8; KEY_LEN]>> = None;
        for w in &image.wraps {
            if let Some(k) = try_wrap(w, &unlock)? {
                data_key = Some(k);
                break;
            }
        }
        let data_key = data_key.ok_or(unlock.failure())?;
        let (Some(nonce), Some(sealed)) = (from_hex(&image.nonce), from_hex(&image.ciphertext))
        else {
            return Err(StoreError::Corrupt);
        };
        let plain =
            unseal(data_key.as_ref(), &nonce, AAD_DATA, &sealed).ok_or(StoreError::Corrupt)?;
        let payload: Contents = serde_json::from_slice(&plain).map_err(|_| StoreError::Corrupt)?;
        Ok(Self {
            path,
            data_key,
            wraps: image.wraps,
            payload,
            generation: image.nonce,
        })
    }

    /// Add a recovery wrap and return the recovery key, to be shown to the person
    /// once ("write this down"). It is not stored anywhere in readable form:
    /// whoever holds it holds the store.
    pub fn add_recovery_wrap(&mut self) -> Result<SecretValue, StoreError> {
        let key = Zeroizing::new(random::<KEY_LEN>()?);
        let nonce = random::<NONCE_LEN>()?;
        let wrapped = seal(key.as_ref(), &nonce, AAD_WRAP, self.data_key.as_ref())?;
        let text = format_recovery(key.as_ref());
        self.push_wrap(Wrap {
            kind: "recovery".into(),
            salt: String::new(),
            kdf: None,
            nonce: to_hex(&nonce),
            wrapped: to_hex(&wrapped),
        })?;
        Ok(SecretValue::from_string(text))
    }

    /// Add an OS-bound wrap so this user, on this machine, opens the store with
    /// no password (an unattended program). Windows (DPAPI) always; macOS (Keychain)
    /// and Linux (Secret Service) with the `os-keystore` feature; otherwise
    /// `OsWrapFailed`. Any process running as the same user can ask: that is
    /// the stated limit of this wrap.
    pub fn add_os_wrap(&mut self) -> Result<(), StoreError> {
        if let Some(blob) = os::protect(self.data_key.as_ref()) {
            return self.push_os_wrap(os::KIND, &blob);
        }
        // Linux with no Secret Service: the per-user systemd credential.
        #[cfg(all(feature = "os-keystore", target_os = "linux"))]
        if let Some(blob) = os::systemd_creds::protect(self.data_key.as_ref()) {
            return self.push_os_wrap(os::systemd_creds::KIND, &blob);
        }
        Err(StoreError::OsWrapFailed)
    }

    fn push_os_wrap(&mut self, kind: &str, blob: &[u8]) -> Result<(), StoreError> {
        self.push_wrap(Wrap {
            kind: kind.into(),
            salt: String::new(),
            kdf: None,
            nonce: String::new(),
            wrapped: to_hex(blob),
        })
    }

    /// Add a second holder: another passphrase that opens the same store (a
    /// second person at a school, DESIGN D6). It has its own salt and the
    /// default Argon2id cost; the first passphrase keeps working. An empty
    /// passphrase is refused, and so is one that already opens the store.
    pub fn add_passphrase_wrap(&mut self, passphrase: &SecretValue) -> Result<(), StoreError> {
        self.add_passphrase_wrap_with_params(passphrase, KdfParams::default())
    }

    /// As [`FileStore::add_passphrase_wrap`] with explicit Argon2id costs.
    pub fn add_passphrase_wrap_with_params(
        &mut self,
        passphrase: &SecretValue,
        kdf: KdfParams,
    ) -> Result<(), StoreError> {
        if passphrase.is_empty() {
            return Err(StoreError::EmptyPassphrase);
        }
        if !kdf.acceptable() {
            return Err(StoreError::Corrupt);
        }
        let unlock = Unlock::Passphrase(passphrase);
        for w in &self.wraps {
            if try_wrap(w, &unlock)?.is_some() {
                return Err(StoreError::DuplicateWrap);
            }
        }
        let wrap = passphrase_wrap(passphrase, &self.data_key, kdf)?;
        self.push_wrap(wrap)
    }

    /// Remove the wrap at `index` (the position in [`FileStore::wrap_kinds`]):
    /// that way of opening the store stops working in the file written now.
    /// The previous generation (`.prev`) is rewritten without the wrap too, so
    /// the store's own files no longer open with it. The last wrap cannot be removed. **This is not revocation**: the data key
    /// is not changed, so anyone who kept a copy of the file from before, and
    /// the passphrase or key of the removed wrap, can still open that copy.
    /// After removing a person, replace the secrets that person could read.
    pub fn remove_wrap(&mut self, index: usize) -> Result<(), StoreError> {
        if index >= self.wraps.len() {
            return Err(StoreError::NotFound);
        }
        if self.wraps.len() == 1 {
            return Err(StoreError::LastWrap);
        }
        let removed = self.wraps.remove(index);
        if let Err(e) = self.save() {
            self.wraps.insert(index, removed);
            return Err(e);
        }
        // `save` kept the file as it was as `.prev`, and that still holds the
        // removed wrap. The payload is unchanged by a removal, so the new file is
        // an equally good previous generation: put it there.
        let prev = sibling(&self.path, "prev");
        let current = fs::read(&self.path).map_err(|_| StoreError::Io)?;
        if write_private_atomic(&prev, &current).is_err() {
            let _ = fs::remove_file(&prev);
            if prev.exists() {
                return Err(StoreError::Io);
            }
        }
        Ok(())
    }

    /// Add a new version of each named entry, in memory, then write once: all
    /// of them are in the file written, or none is and the store is as it was.
    /// Metadata must not hold a secret. Returns the version numbers in order.
    pub fn put_many(
        &mut self,
        items: Vec<(String, SecretValue, BTreeMap<String, String>)>,
    ) -> Result<Vec<u32>, StoreError> {
        for (name, _, _) in &items {
            check_name(name)?;
        }
        let at = now_unix();
        let gone = self.payload.deleted.clone();
        let mut done: Vec<(String, u32)> = Vec::new();
        for (name, value, meta) in items {
            let v = self.next_version(&name);
            self.payload.deleted.remove(&name);
            let list = self.payload.entries.entry(name.clone()).or_default();
            list.push(Version {
                v,
                at,
                value: Zeroizing::new(value.expose().to_vec()),
                meta,
            });
            done.push((name, v));
        }
        if let Err(e) = self.save() {
            for (name, _) in done.iter().rev() {
                if let Some(list) = self.payload.entries.get_mut(name) {
                    list.pop();
                    if list.is_empty() {
                        self.payload.entries.remove(name);
                    }
                }
            }
            self.payload.deleted = gone;
            return Err(e);
        }
        Ok(done.into_iter().map(|(_, v)| v).collect())
    }

    /// Which kinds of wrap the file has (not secret).
    pub fn wrap_kinds(&self) -> Vec<String> {
        self.wraps.iter().map(|w| w.kind.clone()).collect()
    }

    /// Read the unencrypted header of the store file at `path` without
    /// unlocking it: the format and the wraps. Fails for a file that is not a
    /// store of a format this version reads.
    pub fn inspect(path: impl AsRef<Path>) -> Result<Inspection, StoreError> {
        let bytes = match fs::read(path.as_ref()) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(StoreError::NoSuchStore);
            }
            Err(_) => return Err(StoreError::Io),
        };
        let image: FileImage = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if image.format != FORMAT && image.format != FORMAT_DELETED {
            return Err(StoreError::UnsupportedFormat);
        }
        if from_hex(&image.nonce).is_none() || from_hex(&image.ciphertext).is_none() {
            return Err(StoreError::Corrupt);
        }
        Ok(Inspection {
            format: image.format,
            wraps: image
                .wraps
                .iter()
                .map(|w| (w.kind.clone(), w.kdf))
                .collect(),
        })
    }

    /// When version `version` of `name` was written, and its non-secret metadata.
    pub fn version_info(
        &self,
        name: &str,
        version: u32,
    ) -> Result<(u64, BTreeMap<String, String>), StoreError> {
        let v = self
            .versions(name)?
            .iter()
            .find(|x| x.v == version)
            .ok_or(StoreError::NotFound)?;
        Ok((v.at, v.meta.clone()))
    }

    /// The versions of `name` that were replaced at `replaced_by` (seconds since the Unix epoch) or
    /// earlier: what [`FileStore::retire`] would drop. The latest version is never one of them.
    pub fn retirable(&self, name: &str, replaced_by: u64) -> Result<Vec<u32>, StoreError> {
        let list = self.versions(name)?;
        Ok(list
            .windows(2)
            .filter(|pair| pair[1].at <= replaced_by)
            .map(|pair| pair[0].v)
            .collect())
    }

    /// Drop, with their values, the versions [`FileStore::retirable`] names, and return them. It cannot
    /// be undone from this file; `<path>.prev` and any backup still hold them. Numbering goes on.
    pub fn retire(&mut self, name: &str, replaced_by: u64) -> Result<Vec<u32>, StoreError> {
        let gone = self.retirable(name, replaced_by)?;
        if gone.is_empty() {
            return Ok(gone);
        }
        let list = self
            .payload
            .entries
            .get_mut(name)
            .ok_or(StoreError::NotFound)?;
        let (dropped, kept): (Vec<_>, Vec<_>) = std::mem::take(list)
            .into_iter()
            .partition(|x| gone.contains(&x.v));
        *list = kept;
        if let Err(e) = self.save() {
            // Keep memory and disk the same: put them back in order.
            if let Some(list) = self.payload.entries.get_mut(name) {
                list.extend(dropped);
                list.sort_by_key(|x| x.v);
            }
            return Err(e);
        }
        Ok(gone)
    }

    /// Copy every entry, every version and its metadata into `bundle`, which
    /// must be empty (a store just created with the bundle's own passphrase).
    /// The export bundle is a store file with one passphrase wrap: its format is
    /// the store format, documented in `docs/DESIGN.md`.
    pub fn export_to(&self, bundle: &mut FileStore) -> Result<(), StoreError> {
        if !bundle.payload.entries.is_empty() {
            return Err(StoreError::AlreadyExists);
        }
        for (name, list) in &self.payload.entries {
            let copy = list
                .iter()
                .map(|v| Version {
                    v: v.v,
                    at: v.at,
                    value: v.value.clone(),
                    meta: v.meta.clone(),
                })
                .collect();
            bundle.payload.entries.insert(name.clone(), copy);
        }
        bundle.save()
    }

    /// What importing `src` into this store would do. Reads, writes nothing.
    pub fn plan_import(&self, src: &FileStore) -> Vec<ImportItem> {
        src.payload
            .entries
            .iter()
            .map(|(name, list)| ImportItem {
                name: name.clone(),
                exists: self.payload.entries.contains_key(name),
                versions: u32::try_from(list.len()).unwrap_or(u32::MAX),
            })
            .collect()
    }

    /// Merge `src` into this store in memory and write once. New names come with
    /// all their versions, numbers, times and metadata; a name that was deleted
    /// here comes back as one new version after its last. A name already here is
    /// refused, kept, or given the bundle's latest value as a NEW version,
    /// according to `conflict`; nothing is ever deleted or overwritten. With
    /// [`ImportConflict::Refuse`] and any conflict, nothing is written.
    pub fn apply_import(
        &mut self,
        src: &FileStore,
        conflict: ImportConflict,
    ) -> Result<ImportReport, StoreError> {
        if conflict == ImportConflict::Refuse
            && src
                .payload
                .entries
                .keys()
                .any(|n| self.payload.entries.contains_key(n))
        {
            return Err(StoreError::Conflict);
        }
        let backup: BTreeMap<String, Vec<Version>> = self
            .payload
            .entries
            .iter()
            .map(|(n, l)| {
                let copy = l
                    .iter()
                    .map(|v| Version {
                        v: v.v,
                        at: v.at,
                        value: v.value.clone(),
                        meta: v.meta.clone(),
                    })
                    .collect();
                (n.clone(), copy)
            })
            .collect();
        let gone = self.payload.deleted.clone();
        let mut report = ImportReport::default();
        for (name, list) in &src.payload.entries {
            check_name(name)?;
            // A name that was deleted here comes back as ONE new version after the last it had, so a
            // version number is never reused for different data.
            if !self.payload.entries.contains_key(name)
                && let (Some(g), Some(latest)) = (self.payload.deleted.remove(name), list.last())
            {
                self.payload.entries.insert(
                    name.clone(),
                    vec![Version {
                        v: g.last_v + 1,
                        at: now_unix(),
                        value: latest.value.clone(),
                        meta: latest.meta.clone(),
                    }],
                );
                report.added += 1;
                continue;
            }
            match self.payload.entries.get_mut(name) {
                None => {
                    let copy = list
                        .iter()
                        .map(|v| Version {
                            v: v.v,
                            at: v.at,
                            value: v.value.clone(),
                            meta: v.meta.clone(),
                        })
                        .collect();
                    self.payload.entries.insert(name.clone(), copy);
                    report.added += 1;
                }
                Some(_) if conflict == ImportConflict::Keep => report.kept += 1,
                Some(mine) => {
                    let Some(latest) = list.last() else { continue };
                    let next = mine.last().map_or(1, |l| l.v + 1);
                    mine.push(Version {
                        v: next,
                        at: now_unix(),
                        value: latest.value.clone(),
                        meta: latest.meta.clone(),
                    });
                    report.replaced += 1;
                }
            }
        }
        if let Err(e) = self.save() {
            // Keep memory and disk the same.
            self.payload.entries = backup;
            self.payload.deleted = gone;
            return Err(e);
        }
        Ok(report)
    }

    fn push_wrap(&mut self, w: Wrap) -> Result<(), StoreError> {
        self.wraps.push(w);
        if let Err(e) = self.save() {
            self.wraps.pop();
            return Err(e);
        }
        Ok(())
    }

    /// Write the whole store: new file beside the old one, flushed, then renamed
    /// into place in one rename, keeping the previous generation as `<path>.prev` (a copy, so the live path
    /// is never absent: a reader opens the old file or the new one).
    ///
    /// Refuses with [`StoreError::Changed`] when the file on disk is no longer the image this handle last
    /// read or wrote. The check and the rename are two steps, so two saves at the very same instant can
    /// still race; this catches a stale handle, not a simultaneous one.
    fn save(&mut self) -> Result<(), StoreError> {
        self.check_unchanged()?;
        let nonce = random::<NONCE_LEN>()?;
        let plain =
            Zeroizing::new(serde_json::to_vec(&self.payload).map_err(|_| StoreError::Corrupt)?);
        let sealed = seal(self.data_key.as_ref(), &nonce, AAD_DATA, &plain)?;
        let wraps = self.wraps.clone();
        let image = FileImage {
            format: if self.payload.deleted.is_empty() {
                FORMAT
            } else {
                FORMAT_DELETED
            },
            wraps,
            nonce: to_hex(&nonce),
            ciphertext: to_hex(&sealed),
        };
        let text = serde_json::to_vec_pretty(&image).map_err(|_| StoreError::Corrupt)?;
        let tmp = sibling(&self.path, "tmp");
        let prev = sibling(&self.path, "prev");
        let mut f = create_private(&tmp)?;
        f.write_all(&text).map_err(|_| StoreError::Io)?;
        f.sync_all().map_err(|_| StoreError::Io)?;
        drop(f);
        // Keep the current file as the previous generation by copying it, so the live path is never
        // empty: the new image replaces it in one rename, and a reader sees the old file or the new one.
        match fs::read(&self.path) {
            Ok(current) => write_private_atomic(&prev, &current)?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err(StoreError::Io),
        }
        fs::rename(&tmp, &self.path).map_err(|_| StoreError::Io)?;
        self.generation = to_hex(&nonce);
        Ok(())
    }

    /// Is the file still the image this handle last read or wrote? A handle that has not written yet has
    /// no generation and no file to compare.
    fn check_unchanged(&self) -> Result<(), StoreError> {
        if self.generation.is_empty() {
            return Ok(());
        }
        let bytes = match fs::read(&self.path) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(StoreError::Changed),
            Err(_) => return Err(StoreError::Io),
        };
        let on_disk: FileImage = serde_json::from_slice(&bytes).map_err(|_| StoreError::Corrupt)?;
        if on_disk.nonce == self.generation {
            Ok(())
        } else {
            Err(StoreError::Changed)
        }
    }

    /// The version number the next `put` of `name` gets: after the entry's last version, or after the last
    /// version a deleted entry of that name had, or 1.
    fn next_version(&self, name: &str) -> u32 {
        match self.payload.entries.get(name).and_then(|l| l.last()) {
            Some(last) => last.v + 1,
            None => self.payload.deleted.get(name).map_or(1, |g| g.last_v + 1),
        }
    }

    /// The names that were deleted, with the last version each had and when. Never a value; tombstones are
    /// never pruned.
    #[must_use]
    pub fn deleted(&self) -> Vec<Tombstone> {
        self.payload
            .deleted
            .iter()
            .map(|(name, g)| Tombstone {
                name: name.clone(),
                last_version: g.last_v,
                at: g.at,
            })
            .collect()
    }

    /// Remove the previous generation (`<path>.prev`), which still holds the entries as they were before
    /// the last save. A missing file is not an error. Run after a [`Store::delete`] to take the deleted value
    /// out of the last place it remains in this store's own files.
    pub fn drop_previous(&self) -> Result<(), StoreError> {
        match fs::remove_file(sibling(&self.path, "prev")) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(StoreError::Io),
        }
    }

    fn versions(&self, name: &str) -> Result<&Vec<Version>, StoreError> {
        self.payload.entries.get(name).ok_or(StoreError::NotFound)
    }
}

fn sibling(path: &Path, ext: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(".");
    s.push(ext);
    PathBuf::from(s)
}

/// Write `bytes` to `path` so only the owner can read it, atomically: a private
/// temporary file beside it, flushed, then renamed over the target. A failure
/// leaves the old file as it was.
pub(crate) fn write_private_atomic(path: &Path, bytes: &[u8]) -> Result<(), StoreError> {
    let tmp = sibling(path, "tmp");
    let mut f = create_private(&tmp)?;
    let done = f.write_all(bytes).and_then(|_| f.sync_all());
    drop(f);
    if done.is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(StoreError::Io);
    }
    if fs::rename(&tmp, path).is_err() {
        let _ = fs::remove_file(&tmp);
        return Err(StoreError::Io);
    }
    Ok(())
}

/// Is `path` readable by its owner only? `false` on any doubt.
pub(crate) fn is_private(path: &Path) -> bool {
    os::is_private(path)
}

/// Platform-bound pieces: DPAPI and the owner-only ACL.
mod os {
    use super::StoreError;
    use std::path::Path;

    #[cfg(windows)]
    const ENTROPY: &[u8] = b"secretant-1-os-wrap";

    #[cfg(windows)]
    pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData,
        };
        let input = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let ent = CRYPT_INTEGER_BLOB {
            cbData: ENTROPY.len() as u32,
            pbData: ENTROPY.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: pointers are valid for the call; DPAPI allocates `out`, which is
        // copied and freed below.
        unsafe {
            if CryptProtectData(
                &input,
                std::ptr::null(),
                &ent,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            ) == 0
            {
                return None;
            }
            let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
            LocalFree(out.pbData as _);
            Some(v)
        }
    }

    #[cfg(windows)]
    pub fn unprotect(blob: &[u8]) -> Option<zeroize::Zeroizing<Vec<u8>>> {
        use windows_sys::Win32::Foundation::LocalFree;
        use windows_sys::Win32::Security::Cryptography::{
            CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptUnprotectData,
        };
        let input = CRYPT_INTEGER_BLOB {
            cbData: blob.len() as u32,
            pbData: blob.as_ptr() as *mut u8,
        };
        let ent = CRYPT_INTEGER_BLOB {
            cbData: ENTROPY.len() as u32,
            pbData: ENTROPY.as_ptr() as *mut u8,
        };
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: as in `protect`; the plaintext buffer is wiped before it is freed.
        unsafe {
            if CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                &ent,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            ) == 0
            {
                return None;
            }
            let slice = std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize);
            let v = zeroize::Zeroizing::new(slice.to_vec());
            zeroize::Zeroize::zeroize(slice);
            LocalFree(out.pbData as _);
            Some(v)
        }
    }

    /// The wrap kind written to the store file.
    #[cfg(windows)]
    pub const KIND: &str = "os-dpapi";
    #[cfg(not(windows))]
    pub const KIND: &str = "os-keystore";

    #[cfg(not(any(
        windows,
        all(feature = "os-keystore", any(target_os = "macos", target_os = "linux"))
    )))]
    pub fn protect(_data: &[u8]) -> Option<Vec<u8>> {
        None
    }

    #[cfg(not(any(
        windows,
        all(feature = "os-keystore", any(target_os = "macos", target_os = "linux"))
    )))]
    pub fn unprotect(_blob: &[u8]) -> Option<zeroize::Zeroizing<Vec<u8>>> {
        None
    }

    /// macOS Keychain and Linux Secret Service. Unlike DPAPI these hold the data
    /// key themselves, so the blob in the store file is only a random item name;
    /// deleting the OS item (or moving the file to another user or machine) makes
    /// this wrap fail, and the passphrase or recovery wrap still opens the store.
    #[cfg(all(feature = "os-keystore", any(target_os = "macos", target_os = "linux")))]
    mod keystore {
        use keyring_core::Entry;
        use std::sync::OnceLock;

        const SERVICE: &str = "secretant-os-wrap";

        fn ready() -> bool {
            static READY: OnceLock<bool> = OnceLock::new();
            *READY.get_or_init(|| {
                if keyring_core::get_default_store().is_some() {
                    return true;
                }
                #[cfg(target_os = "macos")]
                let store = apple_native_keyring_store::keychain::Store::new();
                #[cfg(target_os = "linux")]
                let store = dbus_secret_service_keyring_store::Store::new();
                match store {
                    Ok(st) => {
                        keyring_core::set_default_store(st);
                        true
                    }
                    Err(_) => false,
                }
            })
        }

        pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
            if !ready() {
                return None;
            }
            let mut raw = [0u8; 16];
            getrandom::fill(&mut raw).ok()?;
            let id: String = raw.iter().map(|b| format!("{b:02x}")).collect();
            Entry::new(SERVICE, &id).ok()?.set_secret(data).ok()?;
            Some(id.into_bytes())
        }

        pub fn unprotect(blob: &[u8]) -> Option<zeroize::Zeroizing<Vec<u8>>> {
            if !ready() {
                return None;
            }
            let id = std::str::from_utf8(blob).ok()?;
            let secret = Entry::new(SERVICE, id).ok()?.get_secret().ok()?;
            Some(zeroize::Zeroizing::new(secret))
        }
    }

    #[cfg(all(feature = "os-keystore", any(target_os = "macos", target_os = "linux")))]
    pub use keystore::{protect, unprotect};

    /// Linux without a Secret Service (a server, a container with systemd): the
    /// per-user `systemd-creds` credential. The blob is the credential text that
    /// `systemd-creds --user encrypt` prints; the key stays with the user's
    /// systemd credential store, so another user or machine cannot open it.
    /// The plaintext goes over stdin and stdout only, never argv or a file.
    #[cfg(all(feature = "os-keystore", target_os = "linux"))]
    pub mod systemd_creds {
        use std::io::Write;
        use std::process::{Command, Stdio};

        /// The wrap kind written to the store file.
        pub const KIND: &str = "os-systemd-creds";
        const NAME: &str = "--name=secretant-os-wrap";

        fn run(verb: &str, input: &[u8]) -> Option<zeroize::Zeroizing<Vec<u8>>> {
            let mut child = Command::new("systemd-creds")
                .args(["--user", verb, NAME, "-", "-"])
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            child.stdin.take()?.write_all(input).ok()?;
            let out = child.wait_with_output().ok()?;
            let text = zeroize::Zeroizing::new(out.stdout);
            (out.status.success() && !text.is_empty()).then_some(text)
        }

        pub fn protect(data: &[u8]) -> Option<Vec<u8>> {
            run("encrypt", data).map(|t| t.to_vec())
        }

        pub fn unprotect(blob: &[u8]) -> Option<zeroize::Zeroizing<Vec<u8>>> {
            run("decrypt", blob)
        }
    }

    /// Windows: true when the ACL lists no principal but the current user.
    #[cfg(windows)]
    pub fn is_private(path: &Path) -> bool {
        use std::process::Command;
        let Ok(user) = std::env::var("USERNAME") else {
            return false;
        };
        let Some(listing) = Command::new("icacls")
            .arg(path)
            .output()
            .ok()
            .filter(|o| o.status.success())
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&listing.stdout).into_owned();
        let prefix = path.to_string_lossy().into_owned();
        let me = user.to_lowercase();
        let mut seen_me = false;
        for line in text.lines() {
            let Some(end) = line.find(":(") else { continue };
            let head = line[..end].trim();
            let name = head.strip_prefix(prefix.as_str()).unwrap_or(head).trim();
            if name.is_empty() {
                continue;
            }
            if name.to_lowercase().ends_with(&me) {
                seen_me = true;
            } else {
                return false;
            }
        }
        seen_me
    }

    /// Windows: remove inherited access, grant the current user, then remove every
    /// other principal that still holds an explicit entry (an administrator's
    /// token adds its own defaults), and read the ACL back.
    #[cfg(windows)]
    pub fn restrict(path: &Path) -> Result<(), StoreError> {
        use std::process::Command;
        let user = std::env::var("USERNAME").map_err(|_| StoreError::Io)?;
        let who = match std::env::var("USERDOMAIN") {
            Ok(d) if !d.is_empty() => format!("{d}\\{user}"),
            _ => user.clone(),
        };
        let run = |args: &[&std::ffi::OsStr]| {
            Command::new("icacls")
                .args(args)
                .output()
                .ok()
                .filter(|o| o.status.success())
        };
        let p = path.as_os_str();
        let grant = std::ffi::OsString::from(format!("{who}:(F)"));
        run(&[
            p,
            "/inheritance:r".as_ref(),
            "/grant:r".as_ref(),
            grant.as_os_str(),
        ])
        .ok_or(StoreError::Io)?;
        let listing = run(&[p]).ok_or(StoreError::Io)?;
        let text = String::from_utf8_lossy(&listing.stdout).into_owned();
        let prefix = path.to_string_lossy().into_owned();
        let me = user.to_lowercase();
        for line in text.lines() {
            let Some(end) = line.find(":(") else { continue };
            let head = line[..end].trim();
            let name = head.strip_prefix(prefix.as_str()).unwrap_or(head).trim();
            if name.is_empty() || name.to_lowercase().ends_with(&me) {
                continue;
            }
            run(&[p, "/remove:g".as_ref(), name.as_ref()]).ok_or(StoreError::Io)?;
        }
        Ok(())
    }

    #[cfg(not(windows))]
    pub fn restrict(_path: &Path) -> Result<(), StoreError> {
        Ok(()) // created 0600 already
    }

    #[cfg(not(windows))]
    pub fn is_private(path: &Path) -> bool {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o077 == 0)
        }
        #[cfg(not(unix))]
        {
            let _ = path;
            false
        }
    }
}

impl Store for FileStore {
    fn put(
        &mut self,
        name: &str,
        value: SecretValue,
        metadata: BTreeMap<String, String>,
    ) -> Result<u32, StoreError> {
        check_name(name)?;
        let v = self.next_version(name);
        let gone = self.payload.deleted.remove(name);
        let list = self.payload.entries.entry(name.to_string()).or_default();
        list.push(Version {
            v,
            at: now_unix(),
            value: Zeroizing::new(value.expose().to_vec()),
            meta: metadata,
        });
        if let Err(e) = self.save() {
            // Keep memory and disk the same: undo the in-memory add.
            let list = self.payload.entries.get_mut(name);
            if let Some(list) = list {
                list.pop();
                if list.is_empty() {
                    self.payload.entries.remove(name);
                }
            }
            if let Some(g) = gone {
                self.payload.deleted.insert(name.to_string(), g);
            }
            return Err(e);
        }
        Ok(v)
    }

    fn get(&self, name: &str) -> Result<SecretValue, StoreError> {
        let last = self.versions(name)?.last().ok_or(StoreError::NotFound)?;
        Ok(SecretValue::new(last.value.to_vec()))
    }

    fn get_version(&self, name: &str, version: u32) -> Result<SecretValue, StoreError> {
        let found = self
            .versions(name)?
            .iter()
            .find(|x| x.v == version)
            .ok_or(StoreError::NotFound)?;
        Ok(SecretValue::new(found.value.to_vec()))
    }

    fn list(&self) -> Vec<String> {
        self.payload.entries.keys().cloned().collect()
    }

    fn delete(&mut self, name: &str) -> Result<u32, StoreError> {
        let removed = self
            .payload
            .entries
            .remove(name)
            .ok_or(StoreError::NotFound)?;
        let last_v = removed.last().map_or(0, |l| l.v);
        self.payload.deleted.insert(
            name.to_string(),
            Gone {
                last_v,
                at: now_unix(),
            },
        );
        if let Err(e) = self.save() {
            // Keep memory and disk the same: put the entry back.
            self.payload.deleted.remove(name);
            self.payload.entries.insert(name.to_string(), removed);
            return Err(e);
        }
        Ok(last_v)
    }

    fn describe(&self, name: &str) -> Result<EntryInfo, StoreError> {
        let vs = self.versions(name)?;
        let last = vs.last().ok_or(StoreError::NotFound)?;
        Ok(EntryInfo {
            latest: last.v,
            versions: vs.len() as u32,
            updated_unix: last.at,
            metadata: last.meta.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CANARY: &str = "hunter2-canary-store";
    const FAST: KdfParams = KdfParams {
        m_kib: 8,
        t: 1,
        p: 1,
    };

    fn pass(s: &str) -> SecretValue {
        SecretValue::from_string(s.to_string())
    }

    fn contains(hay: &[u8], needle: &[u8]) -> bool {
        hay.windows(needle.len()).any(|w| w == needle)
    }

    fn new_store(dir: &tempfile::TempDir) -> FileStore {
        FileStore::create_with_params(dir.path().join("s.secretant"), &pass("pw"), FAST).unwrap()
    }

    #[test]
    fn a_version_is_retirable_from_the_second_its_successor_is_that_old() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = FileStore::create_with_params(dir.path().join("s"), &pass("pw"), FAST).unwrap();
        for v in ["v1", "v2"] {
            s.put("a", SecretValue::from_string(v.into()), BTreeMap::new())
                .unwrap();
        }
        let replaced = s.version_info("a", 2).unwrap().0;
        assert_eq!(s.retirable("a", replaced - 1).unwrap(), Vec::<u32>::new());
        assert_eq!(s.retirable("a", replaced).unwrap(), [1]);
        // The latest is never one of them, however late the time.
        assert_eq!(s.retire("a", u64::MAX).unwrap(), [1]);
        assert_eq!(s.retire("a", u64::MAX).unwrap(), Vec::<u32>::new());
        assert_eq!(s.get("a").unwrap().expose(), b"v2");
    }

    #[test]
    fn every_error_class_says_what_to_do_next_and_names_nothing() {
        use StoreError::*;
        let all = [
            NotFound,
            WrongPassphrase,
            Corrupt,
            UnsupportedFormat,
            WrongRecoveryKey,
            OsWrapFailed,
            AlreadyExists,
            NoSuchStore,
            Conflict,
            EmptyPassphrase,
            DuplicateWrap,
            LastWrap,
            BadName,
            Io,
        ];
        for e in all {
            let text = e.to_string();
            // a sentence with a clause after the class: "what happened; what to do"
            assert!(text.contains("; "), "no next step in: {text}");
        }
        for e in [
            crate::ReadError::NotFound,
            crate::ReadError::Denied,
            crate::ReadError::Unreachable,
            crate::ReadError::TimedOut,
        ] {
            assert!(e.to_string().contains(": "), "no next step in: {e}");
        }
    }

    #[test]
    fn put_get_list_describe_round_trip_across_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        {
            let mut s = new_store(&dir);
            let mut meta = BTreeMap::new();
            meta.insert("purpose".to_string(), "db".to_string());
            assert_eq!(
                s.put("A", SecretValue::from_string(CANARY.into()), meta)
                    .unwrap(),
                1
            );
            assert_eq!(
                s.put("A", SecretValue::from_string("two".into()), BTreeMap::new())
                    .unwrap(),
                2
            );
            s.put("B", SecretValue::from_string("b".into()), BTreeMap::new())
                .unwrap();
        }
        let s = FileStore::open(&path, &pass("pw")).unwrap();
        assert_eq!(s.list(), vec!["A".to_string(), "B".to_string()]);
        assert!(s.get("A").unwrap().expose() == b"two");
        assert!(s.get_version("A", 1).unwrap().expose() == CANARY.as_bytes());
        let d = s.describe("A").unwrap();
        assert_eq!((d.latest, d.versions), (2, 2));
        assert_eq!(s.get("Z").err(), Some(StoreError::NotFound));
        assert_eq!(s.get_version("A", 9).err(), Some(StoreError::NotFound));
    }

    #[test]
    fn describe_carries_metadata_but_no_value() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = new_store(&dir);
        let mut meta = BTreeMap::new();
        meta.insert("purpose".to_string(), "db".to_string());
        s.put("A", SecretValue::from_string(CANARY.into()), meta)
            .unwrap();
        let d = s.describe("A").unwrap();
        assert_eq!(d.metadata.get("purpose").map(String::as_str), Some("db"));
        assert!(!format!("{d:?}").contains(CANARY));
    }

    #[test]
    fn canary_is_not_in_the_file_in_any_encoding_nor_in_formatting() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "A",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        s.put(
            "A",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        assert!(!format!("{s:?}").contains(CANARY));
        for file in [path.clone(), sibling(&path, "prev")] {
            let bytes = fs::read(file).unwrap();
            let image: FileImage = serde_json::from_slice(&bytes).unwrap();
            // The file text, and the sealed field decoded once: the payload holds
            // the value as hex, so look for the raw and the hex form in both.
            let decoded = from_hex(&image.ciphertext).unwrap();
            for hay in [&bytes, &decoded] {
                assert!(!contains(hay, CANARY.as_bytes()));
                assert!(!contains(hay, to_hex(CANARY.as_bytes()).as_bytes()));
            }
        }
    }

    #[test]
    fn an_empty_passphrase_creates_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("empty.secretant");
        let e = FileStore::create(&path, &pass("")).err().unwrap();
        assert_eq!(e, StoreError::EmptyPassphrase);
        assert!(!path.exists(), "no file was written");
        // Control: a non-empty passphrase creates the file.
        FileStore::create(&path, &pass("CANARY-not-empty")).unwrap();
        assert!(path.exists());
    }

    #[test]
    fn a_second_passphrase_opens_the_store_and_the_first_still_does() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "N",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        s.add_passphrase_wrap_with_params(&pass("CANARY-second-holder"), FAST)
            .unwrap();
        assert_eq!(s.wrap_kinds(), ["passphrase", "passphrase"]);
        for p in ["pw", "CANARY-second-holder"] {
            let o = FileStore::open(&path, &pass(p)).unwrap();
            assert_eq!(o.get("N").unwrap().expose(), CANARY.as_bytes());
        }
        assert_eq!(
            FileStore::open(&path, &pass("neither")).err().unwrap(),
            StoreError::WrongPassphrase
        );
        // The second passphrase is nowhere in the file, in any form.
        let bytes = fs::read(&path).unwrap();
        for form in [
            "CANARY-second-holder".to_string(),
            to_hex(b"CANARY-second-holder"),
        ] {
            assert!(!contains(&bytes, form.as_bytes()));
        }
        // Control: the search does find text that is there.
        assert!(contains(&bytes, b"passphrase"));
    }

    #[test]
    fn adding_an_empty_or_duplicate_passphrase_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        let before = fs::read(&path).unwrap();
        assert_eq!(
            s.add_passphrase_wrap_with_params(&pass(""), FAST).err(),
            Some(StoreError::EmptyPassphrase)
        );
        assert_eq!(
            s.add_passphrase_wrap_with_params(&pass("pw"), FAST).err(),
            Some(StoreError::DuplicateWrap)
        );
        assert_eq!(before, fs::read(&path).unwrap());
        assert_eq!(s.wrap_kinds().len(), 1);
    }

    #[test]
    fn a_removed_wrap_no_longer_opens_and_the_last_one_cannot_be_removed() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.add_passphrase_wrap_with_params(&pass("second"), FAST)
            .unwrap();
        s.remove_wrap(0).unwrap();
        assert_eq!(
            FileStore::open(&path, &pass("pw")).err().unwrap(),
            StoreError::WrongPassphrase
        );
        FileStore::open(&path, &pass("second")).unwrap();
        let before = fs::read(&path).unwrap();
        assert_eq!(s.remove_wrap(0).err(), Some(StoreError::LastWrap));
        assert_eq!(s.remove_wrap(7).err(), Some(StoreError::NotFound));
        assert_eq!(before, fs::read(&path).unwrap());
        FileStore::open(&path, &pass("second")).unwrap();
    }

    #[test]
    fn removal_also_removes_the_wrap_from_the_previous_generation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "N",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        s.add_passphrase_wrap_with_params(&pass("leaver"), FAST)
            .unwrap();
        s.remove_wrap(1).unwrap();
        let prev = sibling(&path, "prev");
        assert!(prev.exists());
        assert_eq!(
            FileStore::open(&prev, &pass("leaver")).err(),
            Some(StoreError::WrongPassphrase)
        );
        // The remaining holder still opens both generations and sees the data.
        let o = FileStore::open(&prev, &pass("pw")).unwrap();
        assert_eq!(o.get("N").unwrap().expose(), CANARY.as_bytes());
        FileStore::open(&path, &pass("pw")).unwrap();
    }

    #[test]
    fn removal_leaves_an_older_copy_openable_so_it_is_not_revocation() {
        // The stated limit, kept as a test so the doc comment cannot drift.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.add_passphrase_wrap_with_params(&pass("leaver"), FAST)
            .unwrap();
        let copy = dir.path().join("older-copy.secretant");
        fs::copy(&path, &copy).unwrap();
        s.remove_wrap(1).unwrap();
        assert!(FileStore::open(&path, &pass("leaver")).is_err());
        FileStore::open(&copy, &pass("leaver")).unwrap();
    }

    #[test]
    fn errors_never_show_the_canary_or_a_name() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            CANARY,
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        let errs = [
            s.get(&format!("{CANARY}-missing")).err().unwrap(),
            FileStore::open(&path, &pass("wrong")).err().unwrap(),
        ];
        for e in errs {
            assert!(!format!("{e:?} {e}").contains(CANARY));
        }
    }

    #[test]
    fn wrong_passphrase_is_a_named_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let _created = new_store(&dir);
        assert_eq!(
            FileStore::open(&path, &pass("nope")).err(),
            Some(StoreError::WrongPassphrase)
        );
    }

    #[test]
    fn every_flipped_byte_of_the_ciphertext_fails_loudly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "A",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        drop(s);
        let good = fs::read(&path).unwrap();
        let image: FileImage = serde_json::from_slice(&good).unwrap();
        let sealed = from_hex(&image.ciphertext).unwrap();
        for i in 0..sealed.len() {
            let mut bad = sealed.clone();
            bad[i] ^= 1;
            let altered = FileImage {
                format: image.format,
                wraps: vec![],
                nonce: image.nonce.clone(),
                ciphertext: to_hex(&bad),
            };
            // Reuse the real wrap.
            let altered = FileImage {
                wraps: image
                    .wraps
                    .iter()
                    .map(|w| Wrap {
                        kind: w.kind.clone(),
                        salt: w.salt.clone(),
                        kdf: w.kdf,
                        nonce: w.nonce.clone(),
                        wrapped: w.wrapped.clone(),
                    })
                    .collect(),
                ..altered
            };
            fs::write(&path, serde_json::to_vec(&altered).unwrap()).unwrap();
            assert_eq!(
                FileStore::open(&path, &pass("pw")).err(),
                Some(StoreError::Corrupt),
                "byte {i}"
            );
        }
    }

    #[test]
    fn altered_nonce_or_wrap_or_garbage_is_an_error_never_a_value() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "A",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        drop(s);
        let good = fs::read_to_string(&path).unwrap();
        let image: FileImage = serde_json::from_str(&good).unwrap();
        // Flip one hex digit of the wrapped key.
        let mut w = from_hex(&image.wraps[0].wrapped).unwrap();
        w[0] ^= 1;
        let mut text = good.clone();
        text = text.replacen(&image.wraps[0].wrapped, &to_hex(&w), 1);
        assert_ne!(text, good, "mutation applied");
        fs::write(&path, &text).unwrap();
        assert!(FileStore::open(&path, &pass("pw")).is_err());
        fs::write(&path, b"not json at all").unwrap();
        assert_eq!(
            FileStore::open(&path, &pass("pw")).err(),
            Some(StoreError::Corrupt)
        );
        fs::write(
            &path,
            b"{\"format\":99,\"wraps\":[],\"nonce\":\"\",\"ciphertext\":\"\"}",
        )
        .unwrap();
        assert_eq!(
            FileStore::open(&path, &pass("pw")).err(),
            Some(StoreError::UnsupportedFormat)
        );
    }

    #[test]
    fn a_hostile_file_cannot_demand_absurd_kdf_cost() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let _created = new_store(&dir);
        let good = fs::read_to_string(&path).unwrap();
        let image: FileImage = serde_json::from_str(&good).unwrap();
        let bad = good.replacen(
            &format!("\"m_kib\": {}", image.wraps[0].kdf.unwrap().m_kib),
            "\"m_kib\": 4000000000",
            1,
        );
        assert_ne!(bad, good, "mutation applied");
        fs::write(&path, bad).unwrap();
        assert_eq!(
            FileStore::open(&path, &pass("pw")).err(),
            Some(StoreError::WrongPassphrase)
        );
    }

    #[test]
    fn key_derivation_costs_are_accepted_only_inside_their_bounds() {
        let k = |m_kib, t, p| KdfParams { m_kib, t, p }.acceptable();
        assert!(k(8, 1, 1));
        assert!(k(128, 1, 16));
        assert!(k(1024 * 1024, 20, 1));
        assert!(!k(127, 1, 16), "memory must be at least 8 KiB per lane");
        assert!(!k(1024 * 1024 + 1, 1, 1));
        assert!(!k(8, 21, 1));
        assert!(!k(8, 0, 1));
        assert!(!k(8, 1, 0));
        assert!(!k(1024, 1, 17));
    }

    #[test]
    fn debug_output_is_a_fixed_redacted_word() {
        let dir = tempfile::tempdir().unwrap();
        let s = new_store(&dir);
        assert_eq!(format!("{s:?}"), "FileStore(<redacted>)");
    }

    #[test]
    fn a_directory_is_an_io_error_and_only_a_missing_file_is_no_such_store() {
        let dir = tempfile::tempdir().unwrap();
        let a_dir = dir.path().join("a-directory");
        fs::create_dir(&a_dir).unwrap();
        assert_eq!(
            FileStore::open(&a_dir, &pass("pw")).err(),
            Some(StoreError::Io)
        );
        assert_eq!(FileStore::inspect(&a_dir).err(), Some(StoreError::Io));
        assert_eq!(
            FileStore::inspect(dir.path().join("none")).err(),
            Some(StoreError::NoSuchStore)
        );
    }

    #[test]
    fn inspect_refuses_a_file_whose_nonce_or_ciphertext_is_not_hex() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        drop(new_store(&dir));
        assert!(FileStore::inspect(&path).is_ok());
        let good: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for field in ["nonce", "ciphertext"] {
            let mut bad = good.clone();
            bad[field] = serde_json::json!("not-hex");
            fs::write(&path, serde_json::to_vec(&bad).unwrap()).unwrap();
            assert_eq!(
                FileStore::inspect(&path).err(),
                Some(StoreError::Corrupt),
                "{field}"
            );
        }
    }

    #[test]
    fn put_many_returns_each_new_version_and_stamps_a_real_time() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = new_store(&dir);
        let item = |n: &str, v: &str| {
            (
                n.to_string(),
                SecretValue::from_string(v.into()),
                BTreeMap::from([("k".to_string(), "m".to_string())]),
            )
        };
        assert_eq!(
            s.put_many(vec![item("A", "1"), item("B", "1")]).unwrap(),
            vec![1, 1]
        );
        assert_eq!(
            s.put_many(vec![item("A", "2"), item("B", "2")]).unwrap(),
            vec![2, 2]
        );
        let (at, meta) = s.version_info("A", 2).unwrap();
        assert!(at > 1_700_000_000, "a real clock reading, not 0 or 1: {at}");
        assert_eq!(meta.get("k").map(String::as_str), Some("m"));
        assert_eq!(s.version_info("A", 3).err(), Some(StoreError::NotFound));
        assert_eq!(s.version_info("none", 1).err(), Some(StoreError::NotFound));
    }

    #[test]
    fn a_passphrase_wrap_added_with_default_costs_opens_the_store() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("v".into()), BTreeMap::new())
            .unwrap();
        s.add_passphrase_wrap(&pass("second")).unwrap();
        assert_eq!(
            FileStore::open(&path, &pass("second"))
                .unwrap()
                .get("A")
                .unwrap()
                .expose(),
            b"v"
        );
        assert_eq!(
            FileStore::open(&path, &pass("pw"))
                .unwrap()
                .get("A")
                .unwrap()
                .expose(),
            b"v"
        );
    }

    #[test]
    fn create_refuses_to_overwrite_and_open_reports_missing() {
        let dir = tempfile::tempdir().unwrap();
        let _created = new_store(&dir);
        let path = dir.path().join("s.secretant");
        assert_eq!(
            FileStore::create_with_params(&path, &pass("pw"), FAST).err(),
            Some(StoreError::AlreadyExists)
        );
        assert_eq!(
            FileStore::open(dir.path().join("none"), &pass("pw")).err(),
            Some(StoreError::NoSuchStore)
        );
    }

    #[test]
    fn bad_names_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = new_store(&dir);
        for n in ["", "a\nb", "a\u{0}b"] {
            assert_eq!(
                s.put(n, SecretValue::from_string("x".into()), BTreeMap::new())
                    .err(),
                Some(StoreError::BadName)
            );
        }
    }

    #[test]
    fn one_previous_generation_is_kept_and_opens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("one".into()), BTreeMap::new())
            .unwrap();
        s.put("A", SecretValue::from_string("two".into()), BTreeMap::new())
            .unwrap();
        let prev = FileStore::open(sibling(&path, "prev"), &pass("pw")).unwrap();
        assert!(prev.get("A").unwrap().expose() == b"one");
        assert!(!sibling(&path, "tmp").exists());
    }

    #[test]
    fn each_write_uses_a_fresh_nonce() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("x".into()), BTreeMap::new())
            .unwrap();
        let n1 = serde_json::from_slice::<FileImage>(&fs::read(&path).unwrap())
            .unwrap()
            .nonce;
        s.put("A", SecretValue::from_string("x".into()), BTreeMap::new())
            .unwrap();
        let n2 = serde_json::from_slice::<FileImage>(&fs::read(&path).unwrap())
            .unwrap()
            .nonce;
        assert_ne!(n1, n2);
    }

    fn drop_wraps_except(path: &Path, keep: &str) {
        let mut image: FileImage = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        image.wraps.retain(|w| w.kind == keep);
        assert_eq!(image.wraps.len(), 1, "exactly one wrap kept");
        fs::write(path, serde_json::to_vec(&image).unwrap()).unwrap();
    }

    fn other_recovery_key() -> SecretValue {
        let dir = tempfile::tempdir().unwrap();
        let mut s = FileStore::create_with_params(dir.path().join("o"), &pass("x"), FAST).unwrap();
        s.add_recovery_wrap().unwrap()
    }

    #[test]
    fn recovery_key_opens_and_is_not_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("v".into()), BTreeMap::new())
            .unwrap();
        let key = s.add_recovery_wrap().unwrap();
        assert!(format!("{key:?}").contains("redacted"));
        drop(s);
        let bytes = fs::read(&path).unwrap();
        assert!(!contains(&bytes, key.expose()));
        let compact: Vec<u8> = key
            .expose()
            .iter()
            .copied()
            .filter(|b| *b != b'-')
            .collect();
        assert!(!contains(&bytes, &compact));
        let s = FileStore::open_with(&path, Unlock::Recovery(&key)).unwrap();
        assert!(s.get("A").unwrap().expose() == b"v");
        // Pasted with spaces and capitals still works.
        let loose = SecretValue::from_string(
            std::str::from_utf8(key.expose())
                .unwrap()
                .replace('-', " ")
                .to_uppercase(),
        );
        assert!(FileStore::open_with(&path, Unlock::Recovery(&loose)).is_ok());
    }

    #[test]
    fn wrong_recovery_key_is_a_named_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        let key = s.add_recovery_wrap().unwrap();
        let other = other_recovery_key();
        assert_ne!(key.expose(), other.expose());
        for bad in [other, pass("short"), pass("")] {
            assert_eq!(
                FileStore::open_with(&path, Unlock::Recovery(&bad)).err(),
                Some(StoreError::WrongRecoveryKey)
            );
        }
    }

    #[test]
    fn losing_one_wrap_still_opens_through_another() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("v".into()), BTreeMap::new())
            .unwrap();
        let key = s.add_recovery_wrap().unwrap();
        drop(s);
        assert_eq!(
            FileStore::open(&path, &pass("pw")).unwrap().wrap_kinds(),
            vec!["passphrase".to_string(), "recovery".to_string()]
        );
        // Lose the passphrase wrap: the recovery key still opens it.
        let backup = fs::read(&path).unwrap();
        drop_wraps_except(&path, "recovery");
        assert_eq!(
            FileStore::open(&path, &pass("pw")).err(),
            Some(StoreError::WrongPassphrase)
        );
        assert!(FileStore::open_with(&path, Unlock::Recovery(&key)).is_ok());
        // Lose the recovery wrap: the passphrase still opens it.
        fs::write(&path, backup).unwrap();
        drop_wraps_except(&path, "passphrase");
        assert!(FileStore::open(&path, &pass("pw")).is_ok());
        assert_eq!(
            FileStore::open_with(&path, Unlock::Recovery(&key)).err(),
            Some(StoreError::WrongRecoveryKey)
        );
    }

    #[test]
    fn no_wrap_that_opens_is_a_named_error_for_each_kind() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let _created = new_store(&dir); // passphrase wrap only
        assert_eq!(
            FileStore::open_with(&path, Unlock::Os).err(),
            Some(StoreError::OsWrapFailed)
        );
        assert_eq!(
            FileStore::open_with(&path, Unlock::Recovery(&pass("a"))).err(),
            Some(StoreError::WrongRecoveryKey)
        );
    }

    #[test]
    fn adding_a_wrap_keeps_entries_and_the_same_data_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("v".into()), BTreeMap::new())
            .unwrap();
        let before = s.data_key.to_vec();
        s.add_recovery_wrap().unwrap();
        assert_eq!(before, s.data_key.to_vec());
        drop(s);
        assert!(
            FileStore::open(&path, &pass("pw"))
                .unwrap()
                .get("A")
                .is_ok()
        );
    }

    #[cfg(windows)]
    #[test]
    fn os_wrap_opens_for_this_user_with_no_password() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "A",
            SecretValue::from_string(CANARY.into()),
            BTreeMap::new(),
        )
        .unwrap();
        s.add_os_wrap().unwrap();
        drop(s);
        let bytes = fs::read(&path).unwrap();
        assert!(!contains(&bytes, CANARY.as_bytes()));
        let s = FileStore::open_with(&path, Unlock::Os).unwrap();
        assert!(s.get("A").unwrap().expose() == CANARY.as_bytes());
        // A damaged blob does not open.
        let mut image: FileImage = serde_json::from_slice(&bytes).unwrap();
        for w in image.wraps.iter_mut().filter(|w| w.kind == "os-dpapi") {
            let mut b = from_hex(&w.wrapped).unwrap();
            let last = b.len() - 1;
            b[last] ^= 1;
            w.wrapped = to_hex(&b);
        }
        fs::write(&path, serde_json::to_vec(&image).unwrap()).unwrap();
        assert_eq!(
            FileStore::open_with(&path, Unlock::Os).err(),
            Some(StoreError::OsWrapFailed)
        );
    }

    #[cfg(not(any(
        windows,
        all(feature = "os-keystore", any(target_os = "macos", target_os = "linux"))
    )))]
    #[test]
    fn os_wrap_is_a_named_error_where_unsupported() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = new_store(&dir);
        assert_eq!(s.add_os_wrap().err(), Some(StoreError::OsWrapFailed));
        assert_eq!(s.wrap_kinds(), vec!["passphrase".to_string()]);
    }

    /// Where an OS wrap works: Windows always, macOS and Linux with `os-keystore`.
    /// CI runs these on a real Keychain (macos-latest) and a gnome-keyring Secret
    /// Service (ubuntu-latest, `.github/workflows/os-store-probe.yml`).
    #[cfg(any(
        windows,
        all(feature = "os-keystore", any(target_os = "macos", target_os = "linux"))
    ))]
    #[test]
    fn os_wrap_round_trips_and_a_wrong_item_does_not_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "A",
            SecretValue::from_string("CANARY-os-wrap-5b1e".into()),
            BTreeMap::new(),
        )
        .unwrap();
        // No OS key store on this machine (a plain `--all-features` run): skip, loudly.
        // The dedicated CI jobs set SECRETANT_OS_WRAP_REQUIRED=1, so there it must work.
        if let Err(e) = s.add_os_wrap() {
            assert!(
                !cfg!(windows) && std::env::var_os("SECRETANT_OS_WRAP_REQUIRED").is_none(),
                "the OS key store is required here but failed: {e}"
            );
            eprintln!("skipped: no OS key store (set SECRETANT_OS_WRAP_REQUIRED=1 to require it)");
            return;
        }
        // Linux without a Secret Service falls back to `systemd-creds`: either kind is the OS wrap.
        let os_kind = s
            .wrap_kinds()
            .into_iter()
            .find(|k| k.starts_with("os-"))
            .expect("an OS wrap was added");
        let reopened = FileStore::open_with(&path, Unlock::Os).unwrap();
        assert_eq!(reopened.get("A").unwrap().expose(), b"CANARY-os-wrap-5b1e");
        // The file holds no copy of the value or of the data key in the clear.
        assert!(
            !String::from_utf8_lossy(&fs::read(&path).unwrap()).contains("CANARY-os-wrap-5b1e")
        );
        // Negative control: the same file with the wrap pointing at another item must fail.
        let mut image: FileImage = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for w in image.wraps.iter_mut().filter(|w| w.kind == os_kind) {
            let mut blob = from_hex(&w.wrapped).unwrap();
            blob[0] ^= 0x01;
            w.wrapped = to_hex(&blob);
        }
        fs::write(&path, serde_json::to_vec(&image).unwrap()).unwrap();
        assert_eq!(
            FileStore::open_with(&path, Unlock::Os).err(),
            Some(StoreError::OsWrapFailed)
        );
    }

    /// The `systemd-creds` wrap, forced (the Secret Service wrap would win in
    /// `add_os_wrap` where both exist). CI sets SECRETANT_SYSTEMD_CREDS_REQUIRED=1.
    #[cfg(all(feature = "os-keystore", target_os = "linux"))]
    #[test]
    fn systemd_creds_wrap_round_trips_and_a_damaged_blob_does_not_open() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put(
            "A",
            SecretValue::from_string("CANARY-systemd-creds-7c2d".into()),
            BTreeMap::new(),
        )
        .unwrap();
        let Some(blob) = os::systemd_creds::protect(s.data_key.as_ref()) else {
            assert!(
                std::env::var_os("SECRETANT_SYSTEMD_CREDS_REQUIRED").is_none(),
                "systemd-creds is required here but failed"
            );
            eprintln!("skipped: no user systemd-creds (set SECRETANT_SYSTEMD_CREDS_REQUIRED=1)");
            return;
        };
        s.push_os_wrap(os::systemd_creds::KIND, &blob).unwrap();
        let reopened = FileStore::open_with(&path, Unlock::Os).unwrap();
        assert_eq!(
            reopened.get("A").unwrap().expose(),
            b"CANARY-systemd-creds-7c2d"
        );
        let text = String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned();
        assert!(!text.contains("CANARY-systemd-creds-7c2d"));
        // Negative control: a damaged credential must fail with the named error.
        let mut image: FileImage = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        for w in image
            .wraps
            .iter_mut()
            .filter(|w| w.kind == os::systemd_creds::KIND)
        {
            let mut b = from_hex(&w.wrapped).unwrap();
            let mid = b.len() / 2;
            b[mid] = if b[mid] == b'A' { b'B' } else { b'A' };
            w.wrapped = to_hex(&b);
        }
        fs::write(&path, serde_json::to_vec(&image).unwrap()).unwrap();
        assert_eq!(
            FileStore::open_with(&path, Unlock::Os).err(),
            Some(StoreError::OsWrapFailed)
        );
    }

    /// The Keychain / Secret Service wrap itself, not through `add_os_wrap` (which on Linux falls back
    /// to `systemd-creds` and would hide a broken keystore). CI sets SECRETANT_OS_WRAP_REQUIRED=1.
    #[cfg(all(feature = "os-keystore", any(target_os = "macos", target_os = "linux")))]
    #[test]
    fn os_wrap_keystore_itself_holds_the_key_and_gives_it_back_only_for_its_own_item() {
        let data = b"CANARY-keystore-direct-3e9a";
        let Some(blob) = os::protect(data) else {
            assert!(
                std::env::var_os("SECRETANT_OS_WRAP_REQUIRED").is_none(),
                "the OS key store is required here but did not answer"
            );
            eprintln!("skipped: no OS key store (set SECRETANT_OS_WRAP_REQUIRED=1 to require it)");
            return;
        };
        // The blob is only an item name: the data is not in it.
        assert!(!String::from_utf8_lossy(&blob).contains("CANARY"));
        assert_eq!(
            os::unprotect(&blob).as_deref().map(|v| &v[..]),
            Some(&data[..])
        );
        // Another item name, a name that is not text, and nothing at all give nothing.
        let mut other = blob.clone();
        other[0] = if other[0] == b'0' { b'1' } else { b'0' };
        assert!(os::unprotect(&other).is_none());
        assert!(os::unprotect(&[0xff, 0xfe]).is_none());
        assert!(os::unprotect(b"").is_none());
        // Two protections of the same data are two items.
        assert_ne!(os::protect(data).unwrap(), blob);
    }

    /// `systemd-creds` itself: a damaged credential and an empty result are no key.
    #[cfg(all(feature = "os-keystore", target_os = "linux"))]
    #[test]
    fn systemd_creds_returns_a_key_only_for_a_good_credential_with_something_in_it() {
        let data = b"CANARY-systemd-direct-61fb";
        let Some(blob) = os::systemd_creds::protect(data) else {
            assert!(
                std::env::var_os("SECRETANT_SYSTEMD_CREDS_REQUIRED").is_none(),
                "systemd-creds is required here but failed"
            );
            eprintln!("skipped: no user systemd-creds (set SECRETANT_SYSTEMD_CREDS_REQUIRED=1)");
            return;
        };
        assert_eq!(
            os::systemd_creds::unprotect(&blob)
                .as_deref()
                .map(|v| &v[..]),
            Some(&data[..])
        );
        assert!(os::systemd_creds::unprotect(b"not a credential").is_none());
        // A credential that decrypts to nothing is not a key.
        if let Some(empty) = os::systemd_creds::protect(b"") {
            assert!(os::systemd_creds::unprotect(&empty).is_none());
        }
    }

    #[cfg(unix)]
    #[test]
    fn store_file_is_owner_only_on_unix() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("v".into()), BTreeMap::new())
            .unwrap();
        for f in [path.clone(), sibling(&path, "prev")] {
            assert_eq!(fs::metadata(f).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }

    #[cfg(windows)]
    #[test]
    fn store_file_acl_names_only_the_current_user() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let mut s = new_store(&dir);
        s.put("A", SecretValue::from_string("v".into()), BTreeMap::new())
            .unwrap();
        let out = std::process::Command::new("icacls")
            .arg(&path)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
        let user = std::env::var("USERNAME").unwrap().to_lowercase();
        let entries: Vec<&str> = text.lines().filter(|l| l.contains(":(")).collect();
        assert!(!entries.is_empty(), "probe sees ACL entries");
        for e in &entries {
            assert!(e.contains(&user), "an ACL entry names someone else: {text}");
        }
        for wide in [
            "everyone",
            "builtin\\users",
            "authenticated users",
            "nt authority\\system",
            "administrators",
        ] {
            assert!(!text.contains(wide), "ACL mentions {wide}");
        }
    }
}
