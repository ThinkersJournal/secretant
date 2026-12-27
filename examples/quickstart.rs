// SPDX-License-Identifier: MIT OR Apache-2.0
#[rustfmt::skip]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use secretant::{FileStore, KdfParams, ReadConfig, ReadUnlock, SecretReader, SecretValue, Store};
    let dir = std::env::temp_dir().join(format!("secretant-qs-{}", std::process::id())); std::fs::create_dir_all(&dir)?;
    let (path, pass) = (dir.join("store.json"), || SecretValue::from_string("a long passphrase".into()));
    let mut store = FileStore::create_with_params(&path, &pass(), KdfParams { m_kib: 64, t: 1, p: 1 })?; // passphrase-hashing (KDF) costs made tiny for this example; `FileStore::create` has safe ones
    store.put("API_TOKEN", SecretValue::from_string("s3cret".into()), Default::default())?;
    let config = ReadConfig { path, unlock: ReadUnlock::Passphrase(pass()), timeout: std::time::Duration::from_secs(10) };
    assert_eq!(SecretReader::open(config)?.get("API_TOKEN")?.expose(), b"s3cret");
    std::fs::remove_dir_all(&dir)?; Ok(())
}
