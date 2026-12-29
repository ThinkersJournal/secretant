// SPDX-License-Identifier: MIT OR Apache-2.0
//! The `secretant` command line (ROADMAP row 4).
//!
//! `init`, `put`, `rotate`, `get`, `list`, `delete`, `run NAME[,NAME] -- command args`,
//! `backup`, `restore-test`, `restore`, `doctor`, `export`, `import`, `deliver`, `cloudflare`.
//!
//! Rules this file keeps:
//! - A value is never an argument: `put` and `rotate` read it from standard
//!   input, so it is not in the process list or the shell history.
//! - `list` prints names only. Every error prints a fixed sentence about the
//!   class of failure: no name, no value, no file text.
//! - `run` puts each value in the child's environment only. The unlock secret
//!   (`SECRETANT_PASSPHRASE`) is removed from the child's environment.
//!
//! `deliver` reads a manifest `{"placements":[{"name":"N","file":"PATH"},
//! {"name":"N","env_file":"PATH","var":"VAR"}]}` and keeps its ledger in
//! `MANIFEST.ledger.json`.
//!
//! `cloudflare` reads `{"account_id":"A","script":"S","token":"STORE_NAME",
//! "secrets":[{"name":"STORE_NAME","var":"WORKER_VAR"}]}`; the API token is a stored
//! secret. Worker secrets are write-only, so `verify` says set, unset or stale.
//!
//! Unlock: by default the passphrase is asked on the terminal with no echo
//! (`put` and `rotate` also ask the value that way when standard input is a
//! terminal). With no terminal there is no silent fallback: choose
//! `--passphrase-stdin` (first line of standard input), `--recovery-stdin`
//! (first line), `--os` (the operating system: Windows account, or the macOS Keychain / Linux Secret Service in a build with the `os-keystore` feature) or `--passphrase-env` (the
//! variable `SECRETANT_PASSPHRASE`, only when asked for by name).
//! Store file: `--store PATH`, else `SECRETANT_STORE`, else the per-user default.

use secretant::{
    Action, DeliverError, FileStore, ImportConflict, Ledger, Level, Placement, SecretValue, State,
    Store, StoreError, Target, Unlock,
};
#[cfg(feature = "cloudflare")]
use secretant::{CloudflareError, CloudflareWorker};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};

mod prompt;
use prompt::{Ask, AskError, Terminal};

/// The command line. Parsed by `clap`; the help text is what `--help` prints.
///
/// If several unlock options are given, the first of `--passphrase-stdin`,
/// `--recovery-stdin`, `--os`, `--passphrase-env` (in that order) is used.
///
/// A value is never an argument, so a command that takes one reads it from
/// standard input or the terminal. A parse error prints one fixed sentence and
/// never echoes what was typed.
#[derive(clap::Parser)]
#[command(
    name = "secretant",
    version,
    about = "One place, controlled by its owner, where secrets live"
)]
struct Cli {
    /// The store file (else SECRETANT_STORE, else the per-user default)
    #[arg(long, global = true, value_name = "PATH")]
    store: Option<PathBuf>,
    /// Read the passphrase from the first line of standard input
    #[arg(long, global = true)]
    passphrase_stdin: bool,
    /// Read the recovery key from the first line of standard input
    #[arg(long, global = true)]
    recovery_stdin: bool,
    /// Unlock with the operating system (Windows account; macOS Keychain or Linux with the `os-keystore` feature)
    #[arg(long, global = true)]
    os: bool,
    /// Take the passphrase from the variable SECRETANT_PASSPHRASE
    #[arg(long, global = true)]
    passphrase_env: bool,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(clap::ValueEnum, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Plan,
    Apply,
    Verify,
}

#[derive(clap::ValueEnum, Clone, Copy)]
enum Conflict {
    Keep,
    Replace,
}

#[derive(clap::Subcommand)]
enum Cmd {
    /// Create a store (the new passphrase is asked twice on the terminal)
    Init {
        /// Also add a recovery key, shown once
        #[arg(long)]
        recovery: bool,
        /// Also add the operating-system wrap (Windows; macOS and Linux with the `os-keystore` feature)
        #[arg(long)]
        add_os: bool,
    },
    /// Add a version; the value is asked (no echo) or read from standard input
    Put { name: String },
    /// Like put, but NAME must already exist
    Rotate { name: String },
    /// Print the value to standard output
    Get {
        name: String,
        /// A specific version
        #[arg(long)]
        version: Option<u32>,
    },
    /// Print the names (with `--deleted`: the names that were deleted, with the last version and time)
    List {
        /// Print the deleted names instead
        #[arg(long)]
        deleted: bool,
    },
    /// Delete NAME with all its versions; the name is typed back, or given with --confirm
    Delete {
        name: String,
        /// The name again, for a call with no terminal to type it on
        #[arg(long)]
        confirm: Option<String>,
        /// Also remove the previous generation (`<store>.prev`), which still holds the entry
        #[arg(long)]
        purge_previous: bool,
    },
    /// Run a command with each NAME as an environment variable
    Run {
        /// NAME or NAME,NAME
        names: String,
        /// The command and its arguments, after `--`
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Copy the store file (ciphertext) to DEST; needs no unlock
    Backup { dest: String },
    /// Open BACKUP and decrypt every version; prints counts
    RestoreTest { backup: String },
    /// Put BACKUP in place of the store; needs --replace if a store is already there (the old file is kept as .prev)
    Restore {
        backup: String,
        #[arg(long)]
        replace: bool,
    },
    /// Say which replaced versions of NAME are old enough to drop (SECRETANT_RETIRE_AFTER_DAYS);
    /// `--apply` drops them. The latest version always stays
    Retire {
        name: String,
        /// Drop them; without this nothing changes
        #[arg(long)]
        apply: bool,
    },
    /// Check the store file
    Doctor {
        /// Skip unlocking
        #[arg(long)]
        header_only: bool,
    },
    /// Write every entry to a new store file under its own passphrase
    Export {
        bundle: String,
        #[arg(long)]
        bundle_passphrase_stdin: bool,
    },
    /// Show what an import would do; --apply does it (nothing is deleted)
    Import {
        bundle: String,
        #[arg(long)]
        apply: bool,
        #[arg(long, value_enum)]
        conflict: Option<Conflict>,
        #[arg(long)]
        bundle_passphrase_stdin: bool,
    },
    /// Set a Cloudflare Worker's secrets from the store; prints names and states, never values
    Cloudflare { mode: Mode, manifest: String },
    /// Place values in files named by a JSON manifest; prints names and states, never values
    Deliver { mode: Mode, manifest: String },
}

/// Exit codes: 0 done, 1 refused or failed, 2 wrong usage.
fn main() -> ExitCode {
    use clap::{Parser, error::ErrorKind};
    let cli = match Cli::try_parse_from(std::env::args_os()) {
        Ok(c) => c,
        Err(e) if matches!(e.kind(), ErrorKind::DisplayHelp | ErrorKind::DisplayVersion) => {
            print!("{e}");
            return ExitCode::SUCCESS;
        }
        Err(_) => return usage(),
    };
    match go(cli, &mut Terminal) {
        Ok(code) => code,
        Err(Fail::Usage) => usage(),
        Err(Fail::Store(e)) => {
            eprintln!("secretant: {e}");
            ExitCode::from(1)
        }
        Err(Fail::Text(t)) => {
            eprintln!("secretant: {t}");
            ExitCode::from(1)
        }
        Err(Fail::Detail(t)) => {
            eprintln!("secretant: {t}");
            ExitCode::from(1)
        }
    }
}

/// One fixed sentence: what was typed is never echoed.
fn usage() -> ExitCode {
    eprintln!("secretant: wrong usage; run `secretant --help`");
    ExitCode::from(2)
}

enum Fail {
    Usage,
    Store(StoreError),
    Text(&'static str),
    /// A sentence built from names and positions only, never from a value in the input.
    Detail(String),
}

impl From<StoreError> for Fail {
    fn from(e: StoreError) -> Self {
        Fail::Store(e)
    }
}

enum How {
    Passphrase,
    Recovery,
    Os,
    Env,
    Prompt,
}

/// Standard input, read in the order the command needs it.
struct Input(std::io::Stdin);

impl Input {
    /// One line, without its line ending.
    fn line(&mut self) -> Result<SecretValue, Fail> {
        let mut bytes = Vec::new();
        let mut one = [0u8; 1];
        let mut lock = self.0.lock();
        loop {
            match lock.read(&mut one) {
                Ok(0) => break,
                Ok(_) if one[0] == b'\n' => break,
                Ok(_) => bytes.push(one[0]),
                Err(_) => return Err(Fail::Store(StoreError::Io)),
            }
        }
        if bytes.last() == Some(&b'\r') {
            bytes.pop();
        }
        Ok(SecretValue::new(bytes))
    }

    /// Everything that is left, minus one final line ending (so a multi-line
    /// secret such as a key file keeps its inner lines).
    fn rest(&mut self) -> Result<SecretValue, Fail> {
        let mut bytes = Vec::new();
        self.0
            .lock()
            .read_to_end(&mut bytes)
            .map_err(|_| Fail::Store(StoreError::Io))?;
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
            if bytes.last() == Some(&b'\r') {
                bytes.pop();
            }
        }
        Ok(SecretValue::new(bytes))
    }
}

/// An empty passphrase protects nothing: refuse it wherever one is taken.
fn nonempty(p: SecretValue) -> Result<SecretValue, Fail> {
    if p.is_empty() {
        Err(Fail::Text("an empty passphrase is not allowed"))
    } else {
        Ok(p)
    }
}

fn env_passphrase() -> Result<SecretValue, Fail> {
    let p = std::env::var("SECRETANT_PASSPHRASE")
        .map_err(|_| Fail::Text("SECRETANT_PASSPHRASE is not set"))?;
    nonempty(SecretValue::from_string(p))
}

fn default_store() -> Option<PathBuf> {
    default_store_from(|k| std::env::var_os(k))
}

/// The per-user store path, from a way to read environment variables (a test passes its own).
fn default_store_from(env: impl Fn(&str) -> Option<std::ffi::OsString>) -> Option<PathBuf> {
    if let Some(p) = env("SECRETANT_STORE") {
        return Some(PathBuf::from(p));
    }
    #[cfg(windows)]
    let base = env("APPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = env("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| env("HOME").map(|h| PathBuf::from(h).join(".config")));
    base.map(|b| b.join("secretant").join("store.json"))
}

/// A setting that is a number of days: unset is `None`, anything but a number is wrong usage.
fn days_setting(var: &str) -> Result<Option<u64>, Fail> {
    match std::env::var(var) {
        Ok(v) => v.parse().map(Some).map_err(|_| Fail::Usage),
        Err(std::env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(Fail::Usage),
    }
}

/// The time `days` days before `now`.
fn days_before(now: u64, days: u64) -> u64 {
    now.saturating_sub(days.saturating_mul(86_400))
}

/// Each name with old versions that `retire` would drop, and how many.
fn old_versions(s: &FileStore, days: u64, now: u64) -> Vec<(String, usize)> {
    s.list()
        .into_iter()
        .filter_map(|n| {
            let old = s.retirable(&n, days_before(now, days)).ok()?.len();
            (old > 0).then_some((n, old))
        })
        .collect()
}

const ROTATE_BY: &str = "SECRETANT_ROTATE_BY_DAYS";
const RETIRE_AFTER: &str = "SECRETANT_RETIRE_AFTER_DAYS";

/// The setting `keywrap.methods`, from `SECRETANT_KEYWRAP_METHODS`: the ways a new store may be
/// opened. It only restricts `init`, which always makes a passphrase wrap and makes the others only
/// when a flag asks. Unset allows everything.
fn allowed_by_keywrap_methods(recovery: bool, os: bool) -> Result<(), Fail> {
    let list = match std::env::var("SECRETANT_KEYWRAP_METHODS") {
        Ok(v) => v,
        Err(std::env::VarError::NotPresent) => return Ok(()),
        Err(_) => return Err(Fail::Usage),
    };
    let methods: Vec<&str> = list.split(',').map(str::trim).collect();
    if methods
        .iter()
        .any(|m| !["passphrase", "recovery", "os"].contains(m))
    {
        return Err(Fail::Usage);
    }
    let wanted = [("passphrase", true), ("recovery", recovery), ("os", os)];
    if wanted
        .iter()
        .any(|(name, asked)| *asked && !methods.contains(name))
    {
        return Err(Fail::Text(
            "SECRETANT_KEYWRAP_METHODS does not allow that way of opening the store; nothing was created",
        ));
    }
    Ok(())
}

fn now_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The names whose latest version was written `days` days before `now`, or earlier.
fn overdue(s: &FileStore, days: u64, now: u64) -> Vec<String> {
    let age = days.saturating_mul(86_400);
    s.list()
        .into_iter()
        .filter(|n| {
            s.describe(n)
                .is_ok_and(|i| now.saturating_sub(i.updated_unix) >= age)
        })
        .collect()
}

fn level_tag(l: Level) -> &'static str {
    match l {
        Level::Info => "ok  ",
        Level::Warn => "warn",
        Level::Fail => "FAIL",
        _ => "????",
    }
}

/// A name `run` may put in a child's environment.
fn valid_env_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with(|c: char| c.is_ascii_digit())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A verify run exits 1 when any placement is in any state but in sync: `bad` so far, then one more.
fn still_bad(bad: bool, st: State) -> bool {
    bad || st != State::InSync
}

/// One report line: the secret's name, what happened, and the target (the file, and for an
/// environment file the variable), so placements of one secret in several files can be told apart.
/// Never a value.
fn placement_line(p: &Placement, what: &str) -> String {
    match &p.target {
        Target::File(path) => format!("{} {what}: {}", p.name, path.display()),
        Target::EnvFile { path, var } => {
            format!("{} {what}: {} ({var})", p.name, path.display())
        }
    }
}

fn plan_word(a: Action) -> &'static str {
    match a {
        Action::Create => "create",
        Action::Update => "update",
        Action::Unchanged => "unchanged",
        Action::Blocked => "blocked",
        _ => "unknown",
    }
}

fn verify_word(st: State) -> &'static str {
    match st {
        State::InSync => "in-sync",
        State::Stale => "stale",
        State::Drifted => "drifted",
        State::VersionGone => "version-gone",
        State::Missing => "missing",
        State::LoosePerms => "loose-permissions",
        State::Unreadable => "unreadable",
        _ => "unknown",
    }
}

/// Where the Cloudflare API is. Always Cloudflare's, except in a build with the test-only feature
/// `test-base-url`, which takes SECRETANT_TEST_CF_BASE_URL, and then only for a localhost address:
/// any other address is refused before a request is made, so the token cannot be sent elsewhere.
#[cfg(feature = "cloudflare")]
fn api_base(
    worker: CloudflareWorker,
    env: impl Fn(&str) -> Option<std::ffi::OsString>,
) -> Result<CloudflareWorker, Fail> {
    #[cfg(feature = "test-base-url")]
    if let Some(raw) = env("SECRETANT_TEST_CF_BASE_URL") {
        let url = raw.to_str().and_then(loopback_http_url).ok_or(Fail::Text(
            "the test API address must be http on localhost; nothing was sent",
        ))?;
        egress_allows(&env, host_of(url))?;
        return Ok(worker.with_base_url(url));
    }
    egress_allows(&env, "api.cloudflare.com")?;
    Ok(worker)
}

/// The setting `egress.allow`, from `SECRETANT_EGRESS_ALLOW`: the hosts this command may call,
/// separated by commas. Unset allows the host the command would call anyway; a list without it,
/// an empty list included, refuses before the store is opened.
#[cfg(feature = "cloudflare")]
fn egress_allows(
    env: &impl Fn(&str) -> Option<std::ffi::OsString>,
    host: &str,
) -> Result<(), Fail> {
    let Some(list) = env("SECRETANT_EGRESS_ALLOW") else {
        return Ok(());
    };
    let listed = list
        .to_str()
        .ok_or(Fail::Usage)?
        .split(',')
        .any(|h| h.trim().eq_ignore_ascii_case(host));
    if listed {
        Ok(())
    } else {
        Err(Fail::Text(
            "SECRETANT_EGRESS_ALLOW does not list the host this command would call; nothing was sent",
        ))
    }
}

/// The host of a URL that [`loopback_http_url`] accepted.
#[cfg(feature = "test-base-url")]
fn host_of(url: &str) -> &str {
    let authority = url["http://".len()..].split('/').next().unwrap_or("");
    match authority.find(']') {
        Some(end) => &authority[..=end],
        None => authority.split(':').next().unwrap_or(""),
    }
}

/// `s` if it is `http://` followed by host `localhost`, `127.0.0.1` or `[::1]` (and optionally a
/// port), then nothing or a path; no user information, no other host.
#[cfg(feature = "test-base-url")]
fn loopback_http_url(s: &str) -> Option<&str> {
    let rest = s.strip_prefix("http://")?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.is_empty() || authority.contains(['@', '\\', ' ']) {
        return None;
    }
    let (host, port) = if let Some(after) = authority.strip_prefix('[') {
        let close = after.find(']')?;
        let tail = &after[close + 1..];
        (
            &authority[..close + 2],
            if tail.is_empty() {
                None
            } else {
                Some(tail.strip_prefix(':')?)
            },
        )
    } else {
        match authority.split_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (authority, None),
        }
    };
    if !["localhost", "127.0.0.1", "[::1]"].contains(&host) {
        return None;
    }
    if let Some(p) = port
        && (p.is_empty() || !p.bytes().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    Some(s)
}

#[cfg(feature = "cloudflare")]
fn cf_plan_word(a: Action) -> &'static str {
    match a {
        Action::Create => "create",
        Action::Update => "update",
        Action::Unchanged => "unchanged",
        _ => "unknown",
    }
}

#[cfg(feature = "cloudflare")]
fn cf_verify_word(st: State) -> &'static str {
    match st {
        State::InSync => "set",
        State::Stale => "stale",
        State::Missing => "unset",
        _ => "unknown",
    }
}

#[cfg(feature = "cloudflare")]
fn cf_fail(e: CloudflareError) -> Fail {
    match e {
        CloudflareError::Store(s) => Fail::Store(s),
        CloudflareError::Denied => Fail::Text("Cloudflare refused the token"),
        CloudflareError::NotFound => Fail::Text("Cloudflare has no such account or Worker"),
        CloudflareError::RateLimited => Fail::Text("Cloudflare rate-limited the request"),
        CloudflareError::Unreachable => Fail::Text("Cloudflare could not be reached"),
        CloudflareError::TimedOut => Fail::Text("the request to Cloudflare timed out"),
        CloudflareError::Rejected => Fail::Text("Cloudflare answered with an error"),
        CloudflareError::Unsupported => Fail::Text("a name or value cannot be sent to a Worker"),
        CloudflareError::Ledger => Fail::Text("the delivery ledger could not be written"),
        _ => Fail::Text("Cloudflare delivery failed"),
    }
}

fn ask_fail(e: AskError) -> Fail {
    Fail::Text(match e {
        AskError::NoTerminal => {
            "no terminal to ask on: use --passphrase-stdin, --passphrase-env, --recovery-stdin or --os"
        }
        AskError::Failed => "the terminal could not be read",
        AskError::Mismatch => "the two passphrases differ; nothing was created",
        AskError::Empty => "an empty passphrase is not allowed; nothing was created",
    })
}

fn open(
    path: &PathBuf,
    how: &How,
    input: &mut Input,
    ask: &mut dyn Ask,
) -> Result<FileStore, Fail> {
    match how {
        How::Os => Ok(FileStore::open_with(path, Unlock::Os)?),
        How::Recovery => {
            let k = input.line()?;
            Ok(FileStore::open_with(path, Unlock::Recovery(&k))?)
        }
        How::Passphrase => {
            let p = nonempty(input.line()?)?;
            Ok(FileStore::open_with(path, Unlock::Passphrase(&p))?)
        }
        How::Env => {
            let p = env_passphrase()?;
            Ok(FileStore::open_with(path, Unlock::Passphrase(&p))?)
        }
        How::Prompt => {
            let p = prompt::passphrase(ask).map_err(ask_fail)?;
            Ok(FileStore::open_with(path, Unlock::Passphrase(&p))?)
        }
    }
}

/// Run `f` with the unlock `how` names, without opening a store.
fn with_unlock<T>(
    how: &How,
    input: &mut Input,
    ask: &mut dyn Ask,
    f: impl FnOnce(Unlock<'_>) -> Result<T, StoreError>,
) -> Result<T, Fail> {
    let r = match how {
        How::Os => f(Unlock::Os),
        How::Recovery => {
            let k = input.line()?;
            f(Unlock::Recovery(&k))
        }
        How::Passphrase => {
            let p = nonempty(input.line()?)?;
            f(Unlock::Passphrase(&p))
        }
        How::Env => {
            let p = env_passphrase()?;
            f(Unlock::Passphrase(&p))
        }
        How::Prompt => {
            let p = prompt::passphrase(ask).map_err(ask_fail)?;
            f(Unlock::Passphrase(&p))
        }
    };
    Ok(r?)
}

/// Where a bundle's passphrase comes from.
enum BundleSource {
    /// The next line of standard input (`--bundle-passphrase-stdin`).
    Stdin,
    /// Asked on the terminal, twice, for a bundle being made.
    NewOnTerminal,
    /// Asked on the terminal, once, for a bundle being opened.
    ExistingOnTerminal,
}

/// The passphrase of a bundle, from where `source` says.
fn bundle_passphrase(
    source: BundleSource,
    input: &mut Input,
    ask: &mut dyn Ask,
) -> Result<SecretValue, Fail> {
    match source {
        BundleSource::Stdin => nonempty(input.line()?),
        BundleSource::NewOnTerminal => prompt::new_bundle_passphrase(ask).map_err(bundle_fail),
        BundleSource::ExistingOnTerminal => prompt::bundle_passphrase(ask).map_err(bundle_fail),
    }
}

/// As [`ask_fail`], for the bundle's passphrase: the store's unlock flags do not supply it.
fn bundle_fail(e: AskError) -> Fail {
    match e {
        AskError::NoTerminal => Fail::Text("no terminal to ask on: use --bundle-passphrase-stdin"),
        other => ask_fail(other),
    }
}

fn go(cli: Cli, ask: &mut dyn Ask) -> Result<ExitCode, Fail> {
    let how = if cli.passphrase_stdin {
        How::Passphrase
    } else if cli.recovery_stdin {
        How::Recovery
    } else if cli.os {
        How::Os
    } else if cli.passphrase_env {
        How::Env
    } else {
        How::Prompt
    };
    let path = cli.store.or_else(default_store).ok_or(Fail::Usage)?;
    let mut input = Input(std::io::stdin());

    let is_rotate = matches!(cli.command, Cmd::Rotate { .. });
    match cli.command {
        Cmd::Init {
            recovery: want_recovery,
            add_os: want_os,
        } => {
            allowed_by_keywrap_methods(want_recovery, want_os)?;
            let pass = match how {
                How::Passphrase => nonempty(input.line()?)?,
                How::Env => env_passphrase()?,
                How::Prompt => prompt::new_passphrase(ask).map_err(ask_fail)?,
                _ => return Err(Fail::Usage),
            };
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let mut s = FileStore::create(&path, &pass)?;
            if want_os {
                s.add_os_wrap()?;
            }
            if want_recovery {
                // Shown once, here, and stored nowhere readable.
                let key = s.add_recovery_wrap()?;
                let mut out = std::io::stdout().lock();
                let _ = out.write_all(key.expose());
                let _ = out.write_all(b"\n");
                eprintln!(
                    "secretant: keep the recovery key above somewhere safe; it is not shown again"
                );
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Put { name } | Cmd::Rotate { name } => {
            let mut s = open(&path, &how, &mut input, ask)?;
            if is_rotate {
                s.describe(&name)?;
            }
            let value = if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                ask.secret("Value: ").map_err(ask_fail)?
            } else {
                input.rest()?
            };
            if value.is_empty() {
                return Err(Fail::Text("the value is empty; nothing was stored"));
            }
            let v = s.put(&name, value, BTreeMap::new())?;
            println!("version {v}");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Get { name, version } => {
            let s = open(&path, &how, &mut input, ask)?;
            let value = match version {
                Some(v) => s.get_version(&name, v)?,
                None => s.get(&name)?,
            };
            let mut out = std::io::stdout().lock();
            out.write_all(value.expose())
                .map_err(|_| Fail::Store(StoreError::Io))?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::List { deleted } => {
            let s = open(&path, &how, &mut input, ask)?;
            if deleted {
                for t in s.deleted() {
                    println!(
                        "{} deleted (last version {}, at {})",
                        t.name, t.last_version, t.at
                    );
                }
            } else {
                for n in s.list() {
                    println!("{n}");
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Delete {
            name,
            confirm,
            purge_previous,
        } => {
            let mut s = open(&path, &how, &mut input, ask)?;
            s.describe(&name)?;
            let typed = match confirm {
                Some(c) => c,
                None if std::io::IsTerminal::is_terminal(&std::io::stdin()) => {
                    let t = ask
                        .secret("Type the name to delete it: ")
                        .map_err(ask_fail)?;
                    String::from_utf8_lossy(t.expose()).into_owned()
                }
                None => {
                    return Err(Fail::Text(
                        "no terminal to confirm on: pass --confirm with the name; nothing was deleted",
                    ));
                }
            };
            if typed != name {
                return Err(Fail::Text(
                    "the name typed does not match; nothing was deleted",
                ));
            }
            let last = s.delete(&name)?;
            if purge_previous {
                s.drop_previous()?;
            }
            println!("{name} deleted (last version {last})");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Retire { name, apply } => {
            // The setting only gives the age: nothing is dropped unless `--apply` is typed.
            let days = days_setting(RETIRE_AFTER)?.ok_or(Fail::Text(
                "SECRETANT_RETIRE_AFTER_DAYS is not set: it says how many days a version must have been replaced; nothing was retired",
            ))?;
            let mut s = open(&path, &how, &mut input, ask)?;
            let before = days_before(now_unix(), days);
            let (word, versions) = if apply {
                ("retired", s.retire(&name, before)?)
            } else {
                ("would retire", s.retirable(&name, before)?)
            };
            for v in versions {
                println!("{word} {name} version {v}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Backup { dest } => {
            secretant::backup(&path, std::path::Path::new(&dest))?;
            println!("backup written");
            Ok(ExitCode::SUCCESS)
        }
        Cmd::RestoreTest { backup } => {
            let sum = with_unlock(&how, &mut input, ask, |u| {
                secretant::check_backup(std::path::Path::new(&backup), u)
            })?;
            println!(
                "backup opens: {} entries, {} versions",
                sum.entries, sum.versions
            );
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Restore { backup, replace } => {
            let sum = with_unlock(&how, &mut input, ask, |u| {
                secretant::restore(std::path::Path::new(&backup), &path, u, replace)
            })?;
            println!(
                "restored: {} entries, {} versions",
                sum.entries, sum.versions
            );
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Doctor { header_only } => {
            let days = days_setting(ROTATE_BY)?;
            let retire_after = days_setting(RETIRE_AFTER)?;
            let (findings, due, old) = if header_only {
                (secretant::doctor(&path, None), Vec::new(), Vec::new())
            } else {
                with_unlock(&how, &mut input, ask, |u| {
                    let again = match &u {
                        Unlock::Passphrase(p) => Unlock::Passphrase(p),
                        Unlock::Recovery(k) => Unlock::Recovery(k),
                        Unlock::Os => Unlock::Os,
                    };
                    let findings = secretant::doctor(&path, Some(u));
                    // A store that does not open is already a finding above.
                    let (mut due, mut old) = (Vec::new(), Vec::new());
                    if let Ok(s) = FileStore::open_with(&path, again) {
                        let now = now_unix();
                        due = days.map_or_else(Vec::new, |d| overdue(&s, d, now));
                        old = retire_after.map_or_else(Vec::new, |d| old_versions(&s, d, now));
                    }
                    Ok((findings, due, old))
                })?
            };
            let mut worst = Level::Info;
            for f in &findings {
                let tag = level_tag(f.level);
                println!("{tag} {}", f.hint);
                worst = worst.max(f.level);
            }
            let warn = level_tag(Level::Warn);
            for name in due {
                let d = days.unwrap_or_default();
                println!("{warn} {name}: not changed for {d} days or more; rotate it");
            }
            for (name, n) in old {
                println!("{warn} {name}: {n} old version(s) can be retired");
            }
            Ok(if worst == Level::Fail {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Cmd::Export {
            bundle: dest,
            bundle_passphrase_stdin: from_stdin,
        } => {
            let s = open(&path, &how, &mut input, ask)?;
            let source = if from_stdin {
                BundleSource::Stdin
            } else {
                BundleSource::NewOnTerminal
            };
            let bp = bundle_passphrase(source, &mut input, ask)?;
            let mut bundle = FileStore::create(std::path::Path::new(&dest), &bp)?;
            s.export_to(&mut bundle)?;
            println!("exported {} entries", s.list().len());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Import {
            bundle: src,
            apply,
            conflict,
            bundle_passphrase_stdin: from_stdin,
        } => {
            let conflict = match conflict {
                None => ImportConflict::Refuse,
                Some(Conflict::Keep) => ImportConflict::Keep,
                Some(Conflict::Replace) => ImportConflict::Replace,
            };
            let mut s = open(&path, &how, &mut input, ask)?;
            let source = if from_stdin {
                BundleSource::Stdin
            } else {
                BundleSource::ExistingOnTerminal
            };
            let bp = bundle_passphrase(source, &mut input, ask)?;
            let bundle = FileStore::open_with(std::path::Path::new(&src), Unlock::Passphrase(&bp))?;
            if apply {
                let r = s.apply_import(&bundle, conflict)?;
                println!(
                    "imported: {} added, {} replaced, {} kept",
                    r.added, r.replaced, r.kept
                );
            } else {
                for item in s.plan_import(&bundle) {
                    let what = if item.exists { "exists" } else { "new" };
                    println!("{what:6} {} ({} versions)", item.name, item.versions);
                }
                println!("dry run: nothing was written; add --apply to import");
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Run {
            names: list,
            command,
        } => {
            let Some((program, program_args)) = command.split_first() else {
                return Err(Fail::Usage);
            };
            let s = open(&path, &how, &mut input, ask)?;
            let mut child = Command::new(program);
            child.args(program_args);
            child.env_remove("SECRETANT_PASSPHRASE");
            for name in list.split(',') {
                if !valid_env_name(name) {
                    return Err(Fail::Text(
                        "a name given to run must be a valid environment variable name",
                    ));
                }
                let v = s.get(name)?;
                let text = std::str::from_utf8(v.expose())
                    .map_err(|_| Fail::Text("a value given to run is not text"))?;
                child.env(name, text);
            }
            drop(s);
            let status = child
                .status()
                .map_err(|_| Fail::Text("the command could not be started"))?;
            Ok(ExitCode::from(
                status.code().map_or(1, |c| u8::try_from(c).unwrap_or(1)),
            ))
        }
        #[cfg(not(feature = "cloudflare"))]
        Cmd::Cloudflare { .. } => Err(Fail::Text(
            "this build has no Cloudflare support: build with --features cloudflare",
        )),
        #[cfg(feature = "cloudflare")]
        Cmd::Cloudflare { mode, manifest } => {
            let (worker, token, mappings) = read_cf_manifest(&manifest)?;
            let worker = api_base(worker, |k| std::env::var_os(k))?;
            let s = open(&path, &how, &mut input, ask)?;
            let mut ledger_name = std::ffi::OsString::from(&manifest);
            ledger_name.push(".ledger.json");
            let mut ledger = Ledger::open(PathBuf::from(ledger_name)).map_err(deliver_fail)?;
            let mut bad = false;
            match mode {
                Mode::Plan => {
                    for (i, a) in secretant::cf::plan(&s, &ledger, &worker, &token, &mappings)
                        .map_err(cf_fail)?
                    {
                        println!("{} {}", mappings[i].0, cf_plan_word(a));
                    }
                }
                Mode::Apply => {
                    let n = secretant::cf::apply(&s, &mut ledger, &worker, &token, &mappings)
                        .map_err(cf_fail)?;
                    println!("sent {n} secret(s)");
                }
                Mode::Verify => {
                    for (i, st) in secretant::cf::verify(&s, &ledger, &worker, &token, &mappings)
                        .map_err(cf_fail)?
                    {
                        bad = still_bad(bad, st);
                        println!("{} {}", mappings[i].0, cf_verify_word(st));
                    }
                }
            }
            Ok(if bad {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Cmd::Deliver { mode, manifest } => {
            let placements = read_manifest(&manifest)?;
            // `verify` writes nothing.
            if !matches!(mode, Mode::Verify) {
                allowed_by_delivery_targets(&placements)?;
            }
            let s = open(&path, &how, &mut input, ask)?;
            let mut ledger_name = std::ffi::OsString::from(&manifest);
            ledger_name.push(".ledger.json");
            let mut ledger = Ledger::open(PathBuf::from(ledger_name)).map_err(deliver_fail)?;
            let mut bad = false;
            match mode {
                Mode::Plan => {
                    for (i, a) in secretant::plan(&s, &ledger, &placements) {
                        let word = plan_word(a);
                        let p = &placements[i];
                        let line = if a == Action::Blocked {
                            bad = true;
                            let why = match s.describe(&p.name).and_then(|_| s.get(&p.name)) {
                                Err(e) => e.to_string(),
                                Ok(_) => "the target's parent directory does not exist".to_string(),
                            };
                            placement_line(p, &format!("{word}: {why}"))
                        } else {
                            placement_line(p, word)
                        };
                        println!("{line}");
                    }
                }
                Mode::Apply => {
                    for o in secretant::apply(&s, &mut ledger, &placements) {
                        match o.result {
                            Ok(v) => println!(
                                "{}",
                                placement_line(
                                    &placements[o.index],
                                    &format!("placed version {v}")
                                )
                            ),
                            Err(e) => {
                                bad = true;
                                let what = format!("failed: {e}");
                                println!("{}", placement_line(&placements[o.index], &what));
                            }
                        }
                    }
                }
                Mode::Verify => {
                    for (i, st) in secretant::verify(&s, &ledger, &placements) {
                        bad = still_bad(bad, st);
                        println!("{}", placement_line(&placements[i], verify_word(st)));
                    }
                }
            }
            Ok(if bad {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
    }
}

/// The setting `delivery.targets`, from `SECRETANT_DELIVERY_TARGETS`: the directories `deliver` may
/// write in (and below), written like `PATH`. It names no target, so it can only refuse. Unset
/// limits nothing; set, it refuses the whole manifest before the store is opened if any file is
/// elsewhere, an empty list included. Directories are compared as the system resolves them, and one
/// that cannot be resolved allows nothing and is allowed nothing.
fn allowed_by_delivery_targets(placements: &[Placement]) -> Result<(), Fail> {
    let Some(list) = std::env::var_os("SECRETANT_DELIVERY_TARGETS") else {
        return Ok(());
    };
    let allowed: Vec<PathBuf> = std::env::split_paths(&list)
        .filter_map(|d| std::fs::canonicalize(d).ok())
        .collect();
    for (i, p) in placements.iter().enumerate() {
        let parent = match p.target.path().parent() {
            Some(d) if !d.as_os_str().is_empty() => d,
            _ => std::path::Path::new("."),
        };
        let inside =
            std::fs::canonicalize(parent).is_ok_and(|d| allowed.iter().any(|a| d.starts_with(a)));
        if !inside {
            return Err(Fail::Detail(format!(
                "placements[{i}] is not in a directory SECRETANT_DELIVERY_TARGETS allows; nothing was written"
            )));
        }
    }
    Ok(())
}

fn deliver_fail(e: DeliverError) -> Fail {
    match e {
        DeliverError::Store(s) => Fail::Store(s),
        DeliverError::Io => Fail::Text("a target or the ledger could not be read or written"),
        DeliverError::Unsupported => Fail::Text("the value does not fit that kind of target"),
        _ => Fail::Text("delivery failed"),
    }
}

/// What a manifest must hold: its top-level string fields and its one list of entries (each a name
/// and the fields that entry takes). Used only to word an error, from names and positions.
struct Shape {
    strings: &'static [&'static str],
    list: &'static str,
    entry_strings: &'static [&'static str],
    entry_required: &'static [&'static str],
}

const DELIVER_SHAPE: Shape = Shape {
    strings: &[],
    list: "placements",
    entry_strings: &["name", "file", "env_file", "var"],
    entry_required: &["name"],
};

#[cfg(feature = "cloudflare")]
const CLOUDFLARE_SHAPE: Shape = Shape {
    strings: &["account_id", "script", "token"],
    list: "secrets",
    entry_strings: &["name", "var"],
    entry_required: &["name", "var"],
};

/// Say what is wrong with a manifest that did not parse. The sentence is built only from the names in
/// `shape` and from positions (line, column, list index); nothing the file holds is copied into it,
/// so a value that landed in the wrong field cannot come out in an error.
fn manifest_problem(bytes: &[u8], shape: &Shape) -> String {
    let doc: serde_json::Value = match serde_json::from_slice(bytes) {
        Ok(v) => v,
        Err(e) => {
            return format!(
                "the manifest is not valid JSON (line {}, column {})",
                e.line(),
                e.column()
            );
        }
    };
    let Some(top) = doc.as_object() else {
        return "the manifest is not valid: the top level must be an object".to_string();
    };
    for key in shape.strings {
        match top.get(*key) {
            Some(serde_json::Value::String(_)) => {}
            Some(_) => return format!("the manifest is not valid: \"{key}\" must be a string"),
            None => return format!("the manifest is not valid: \"{key}\" is missing"),
        }
    }
    let list = shape.list;
    let Some(entries) = top.get(list) else {
        return format!("the manifest is not valid: it needs a top-level \"{list}\" list");
    };
    let Some(entries) = entries.as_array() else {
        return format!("the manifest is not valid: \"{list}\" must be a list");
    };
    for (i, entry) in entries.iter().enumerate() {
        let Some(obj) = entry.as_object() else {
            return format!("the manifest is not valid: {list}[{i}] must be an object");
        };
        for key in shape.entry_required {
            if !obj.contains_key(*key) {
                return format!("the manifest is not valid: {list}[{i}] needs \"{key}\"");
            }
        }
        for key in shape.entry_strings {
            match obj.get(*key) {
                None | Some(serde_json::Value::String(_)) => {}
                Some(_) => {
                    return format!(
                        "the manifest is not valid: {list}[{i}] \"{key}\" must be a string"
                    );
                }
            }
        }
    }
    "the manifest is not valid".to_string()
}

/// `/c/Users/x`, the way Git Bash writes a Windows drive: Windows reads it as a path on the current
/// drive, so a delivery to it goes somewhere the writer did not mean.
#[cfg_attr(not(windows), allow(dead_code))]
fn looks_like_msys_path(p: &std::path::Path) -> bool {
    let s = p.to_string_lossy();
    let b = s.as_bytes();
    b.len() >= 2 && b[0] == b'/' && b[1].is_ascii_alphabetic() && (b.len() == 2 || b[2] == b'/')
}

#[derive(serde::Deserialize)]
struct ManifestFile {
    placements: Vec<ManifestEntry>,
}

#[derive(serde::Deserialize)]
struct ManifestEntry {
    name: String,
    file: Option<PathBuf>,
    env_file: Option<PathBuf>,
    var: Option<String>,
}

fn read_manifest(path: &str) -> Result<Vec<Placement>, Fail> {
    let bytes = std::fs::read(path).map_err(|_| Fail::Text("the manifest could not be read"))?;
    let m: ManifestFile = serde_json::from_slice(&bytes)
        .map_err(|_| Fail::Detail(manifest_problem(&bytes, &DELIVER_SHAPE)))?;
    m.placements
        .into_iter()
        .enumerate()
        .map(|(i, e)| {
            let target = match (e.file, e.env_file, e.var) {
                (Some(p), None, None) => Target::File(p),
                (None, Some(path), Some(var)) => Target::EnvFile { path, var },
                _ => {
                    return Err(Fail::Detail(format!(
                        "the manifest is not valid: placements[{i}] needs either \"file\" alone, or \"env_file\" together with \"var\""
                    )));
                }
            };
            #[cfg(windows)]
            if looks_like_msys_path(target.path()) {
                return Err(Fail::Detail(format!(
                    "the manifest is not valid: placements[{i}] has a path that looks like a Git Bash (MSYS) path such as /c/Users/...; use C:/Users/... or C:\\Users\\... instead"
                )));
            }
            Ok(Placement {
                name: e.name,
                target,
            })
        })
        .collect()
}

#[cfg(feature = "cloudflare")]
#[derive(serde::Deserialize)]
struct CfManifest {
    account_id: String,
    script: String,
    token: String,
    secrets: Vec<CfEntry>,
}

#[cfg(feature = "cloudflare")]
#[derive(serde::Deserialize)]
struct CfEntry {
    name: String,
    var: String,
}

#[cfg(feature = "cloudflare")]
type CfPlan = (CloudflareWorker, String, Vec<(String, String)>);

#[cfg(feature = "cloudflare")]
fn read_cf_manifest(path: &str) -> Result<CfPlan, Fail> {
    let bytes = std::fs::read(path).map_err(|_| Fail::Text("the manifest could not be read"))?;
    let m: CfManifest = serde_json::from_slice(&bytes)
        .map_err(|_| Fail::Detail(manifest_problem(&bytes, &CLOUDFLARE_SHAPE)))?;
    let worker = CloudflareWorker::new(m.account_id, m.script);
    Ok((
        worker,
        m.token,
        m.secrets.into_iter().map(|e| (e.name, e.var)).collect(),
    ))
}

#[cfg(test)]
mod word_tests {
    use super::*;
    use std::ffi::OsString;

    fn said(f: Fail) -> String {
        match f {
            Fail::Text(t) => t.to_string(),
            Fail::Store(_) => "STORE".to_string(),
            Fail::Detail(d) => d,
            Fail::Usage => "USAGE".to_string(),
        }
    }

    #[test]
    fn the_default_store_follows_the_environment_in_order() {
        let none = |_: &str| None;
        assert_eq!(default_store_from(none), None);
        let explicit = |k: &str| (k == "SECRETANT_STORE").then(|| OsString::from("x/own.json"));
        assert_eq!(
            default_store_from(explicit),
            Some(PathBuf::from("x/own.json"))
        );
        #[cfg(windows)]
        let home = |k: &str| (k == "APPDATA").then(|| OsString::from("base"));
        #[cfg(not(windows))]
        let home = |k: &str| (k == "XDG_CONFIG_HOME").then(|| OsString::from("base"));
        assert_eq!(
            default_store_from(home),
            Some(PathBuf::from("base").join("secretant").join("store.json"))
        );
        // The explicit variable wins over the per-user one.
        let both = |k: &str| match k {
            "SECRETANT_STORE" => Some(OsString::from("own.json")),
            _ => Some(OsString::from("base")),
        };
        assert_eq!(default_store_from(both), Some(PathBuf::from("own.json")));
        #[cfg(not(windows))]
        {
            let h = |k: &str| (k == "HOME").then(|| OsString::from("/home/u"));
            assert_eq!(
                default_store_from(h),
                Some(PathBuf::from("/home/u/.config/secretant/store.json"))
            );
        }
    }

    #[test]
    fn each_doctor_level_has_its_own_tag() {
        assert_eq!(level_tag(Level::Info), "ok  ");
        assert_eq!(level_tag(Level::Warn), "warn");
        assert_eq!(level_tag(Level::Fail), "FAIL");
    }

    #[test]
    fn run_accepts_only_environment_variable_names() {
        for good in ["A", "_x", "DB_PASSWORD", "a1"] {
            assert!(valid_env_name(good), "{good}");
        }
        for bad in ["", "1A", "A-B", "A B", "A=B", "a.b"] {
            assert!(!valid_env_name(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_report_line_names_the_secret_what_happened_and_the_target() {
        let file = Placement {
            name: "DB".into(),
            target: Target::File(PathBuf::from("out/db")),
        };
        assert_eq!(
            placement_line(&file, "create"),
            format!("DB create: {}", PathBuf::from("out/db").display())
        );
        let env = Placement {
            name: "DB".into(),
            target: Target::EnvFile {
                path: PathBuf::from("app.env"),
                var: "DB_URL".into(),
            },
        };
        assert_eq!(
            placement_line(&env, "placed version 3"),
            "DB placed version 3: app.env (DB_URL)"
        );
    }

    #[test]
    fn only_in_sync_is_not_a_failure() {
        assert!(!still_bad(false, State::InSync));
        assert!(
            still_bad(true, State::InSync),
            "one failure stays a failure"
        );
        for st in [
            State::Stale,
            State::Drifted,
            State::VersionGone,
            State::Missing,
            State::LoosePerms,
            State::Unreadable,
        ] {
            assert!(still_bad(false, st));
            assert!(still_bad(true, st));
        }
    }

    #[test]
    fn every_deliver_plan_and_verify_word_is_its_own() {
        assert_eq!(plan_word(Action::Create), "create");
        assert_eq!(plan_word(Action::Update), "update");
        assert_eq!(plan_word(Action::Unchanged), "unchanged");
        assert_eq!(plan_word(Action::Blocked), "blocked");
        assert_eq!(verify_word(State::InSync), "in-sync");
        assert_eq!(verify_word(State::Stale), "stale");
        assert_eq!(verify_word(State::Drifted), "drifted");
        assert_eq!(verify_word(State::VersionGone), "version-gone");
        assert_eq!(verify_word(State::Missing), "missing");
        assert_eq!(verify_word(State::LoosePerms), "loose-permissions");
        assert_eq!(verify_word(State::Unreadable), "unreadable");
    }

    #[test]
    fn each_delivery_error_has_its_own_sentence() {
        assert_eq!(
            said(deliver_fail(DeliverError::Store(StoreError::NotFound))),
            "STORE"
        );
        assert_eq!(
            said(deliver_fail(DeliverError::Io)),
            "a target or the ledger could not be read or written"
        );
        assert_eq!(
            said(deliver_fail(DeliverError::Unsupported)),
            "the value does not fit that kind of target"
        );
    }

    #[cfg(feature = "test-base-url")]
    #[test]
    fn only_a_localhost_http_address_is_accepted_for_the_test_api() {
        for ok in [
            "http://127.0.0.1:8080/client/v4",
            "http://localhost:1/client/v4",
            "http://localhost/client/v4",
            "http://127.0.0.1",
            "http://[::1]:9000/client/v4",
            "http://[::1]/x",
        ] {
            assert_eq!(loopback_http_url(ok), Some(ok), "{ok}");
        }
        for bad in [
            "https://127.0.0.1/client/v4",
            "http://example.com/client/v4",
            "http://127.0.0.1.evil.example/client/v4",
            "http://127.0.0.1@evil.example/client/v4",
            "http://localhost@evil.example",
            "http://evil.example#@127.0.0.1",
            "http://evil.example/?127.0.0.1",
            "http://localhost.evil.example/",
            "http://127.0.0.1:80:80/",
            "http://127.0.0.1:/",
            "http://127.0.0.1:port/",
            "http://[::1]x/",
            "http://[::2]/",
            "http://[::1/",
            "http://",
            "http:///client/v4",
            "http://127.0.0.1\\@evil.example/",
            "ftp://127.0.0.1/",
            "127.0.0.1",
            "",
        ] {
            assert_eq!(loopback_http_url(bad), None, "{bad}");
        }
    }

    #[cfg(feature = "test-base-url")]
    #[test]
    fn the_test_api_address_is_taken_from_the_environment_or_refused_by_name() {
        let w = || CloudflareWorker::new("a", "s");
        let set = |v: &'static str| {
            move |k: &str| (k == "SECRETANT_TEST_CF_BASE_URL").then(|| OsString::from(v))
        };
        let moved = api_base(w(), set("http://127.0.0.1:5/client/v4"))
            .ok()
            .unwrap();
        assert!(format!("{moved:?}").contains("http://127.0.0.1:5/client/v4"));
        assert_eq!(
            said(
                api_base(w(), set("http://127.0.0.1@evil.example"))
                    .err()
                    .unwrap()
            ),
            "the test API address must be http on localhost; nothing was sent"
        );
        let unset = api_base(w(), |_| None).ok().unwrap();
        assert!(format!("{unset:?}").contains("https://api.cloudflare.com/client/v4"));
    }

    /// A release build has no way to move the API: the variable is not even read.
    #[cfg(all(feature = "cloudflare", not(feature = "test-base-url")))]
    #[test]
    fn a_build_without_the_test_feature_ignores_the_address_variable() {
        let w = CloudflareWorker::new("a", "s");
        let asked = std::cell::Cell::new(false);
        let out = api_base(w, |_| {
            asked.set(true);
            Some(OsString::from("http://127.0.0.1:5/client/v4"))
        })
        .ok()
        .unwrap();
        assert!(!asked.get(), "the variable must not be read");
        assert!(format!("{out:?}").contains("https://api.cloudflare.com/client/v4"));
    }

    #[cfg(feature = "cloudflare")]
    #[test]
    fn every_cloudflare_word_and_error_is_its_own() {
        assert_eq!(cf_plan_word(Action::Create), "create");
        assert_eq!(cf_plan_word(Action::Update), "update");
        assert_eq!(cf_plan_word(Action::Unchanged), "unchanged");
        assert_eq!(cf_verify_word(State::InSync), "set");
        assert_eq!(cf_verify_word(State::Stale), "stale");
        assert_eq!(cf_verify_word(State::Missing), "unset");
        let all = [
            (CloudflareError::Denied, "Cloudflare refused the token"),
            (
                CloudflareError::NotFound,
                "Cloudflare has no such account or Worker",
            ),
            (
                CloudflareError::RateLimited,
                "Cloudflare rate-limited the request",
            ),
            (
                CloudflareError::Unreachable,
                "Cloudflare could not be reached",
            ),
            (
                CloudflareError::TimedOut,
                "the request to Cloudflare timed out",
            ),
            (
                CloudflareError::Rejected,
                "Cloudflare answered with an error",
            ),
            (
                CloudflareError::Unsupported,
                "a name or value cannot be sent to a Worker",
            ),
            (
                CloudflareError::Ledger,
                "the delivery ledger could not be written",
            ),
        ];
        for (e, s) in all {
            assert_eq!(said(cf_fail(e)), s);
        }
        assert_eq!(
            said(cf_fail(CloudflareError::Store(StoreError::NotFound))),
            "STORE"
        );
    }
}

#[cfg(test)]
mod msys_tests {
    use super::looks_like_msys_path;
    use std::path::Path;

    #[test]
    fn drive_style_paths_are_recognised_and_ordinary_ones_are_not() {
        for yes in ["/c/Users/x", "/C/tmp", "/d"] {
            assert!(looks_like_msys_path(Path::new(yes)), "{yes}");
        }
        for no in [
            "C:/Users/x",
            "C:\\Users\\x",
            "/run/app/token",
            "/cc/x",
            "relative/c/x",
            "/",
        ] {
            assert!(!looks_like_msys_path(Path::new(no)), "{no}");
        }
    }
}

#[cfg(test)]
mod rotate_by_tests {
    use super::*;

    #[test]
    fn an_entry_is_due_from_the_second_it_is_that_old() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("s.secretant");
        let pass = SecretValue::from_string("pw".into());
        let params = secretant::KdfParams {
            m_kib: 8,
            t: 1,
            p: 1,
        };
        FileStore::create_with_params(&path, &pass, params).unwrap();
        let mut s = FileStore::open(&path, &pass).unwrap();
        let value = SecretValue::from_string("v".into());
        s.put("a", value, Default::default()).unwrap();
        let written = s.describe("a").unwrap().updated_unix;
        assert_eq!(overdue(&s, 2, written + 172_799), Vec::<String>::new());
        assert_eq!(overdue(&s, 2, written + 172_800), ["a"]);
    }

    #[test]
    fn the_clock_doctor_counts_ages_from_is_the_systems() {
        let system = || {
            let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            since.unwrap().as_secs()
        };
        let before = system();
        let got = now_unix();
        assert!((before..=system()).contains(&got), "{got}");
    }

    #[cfg(feature = "test-base-url")]
    #[test]
    fn the_host_egress_is_checked_against_is_the_urls_without_port_or_path() {
        assert_eq!(host_of("http://127.0.0.1:8080/client/v4"), "127.0.0.1");
        assert_eq!(host_of("http://localhost"), "localhost");
        assert_eq!(host_of("http://[::1]:9/x"), "[::1]");
    }
}
