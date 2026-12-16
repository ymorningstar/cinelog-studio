use aes_gcm::{Aes256Gcm, KeyInit, aead::{Aead, OsRng, rand_core::RngCore}};
use argon2::Argon2;
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VaultError {
    #[error("io: {0}")] Io(#[from] std::io::Error),
    #[error("json: {0}")] Json(#[from] serde_json::Error),
    #[error("wrong passphrase")] WrongPassphrase,
    #[error("crypto failure")] Crypto,
}

#[derive(Serialize, Deserialize)]
struct Blob { salt: String, nonce: String, ciphertext: String }

pub struct Vault { path: PathBuf, key: [u8; 32], entries: BTreeMap<String, String> }

impl Vault {
    pub fn open(path: impl Into<PathBuf>, passphrase: &str) -> Result<Self, VaultError> {
        let path = path.into();
        let mut key = [0u8; 32];
        if path.exists() {
            let blob: Blob = serde_json::from_str(&fs::read_to_string(&path)?)?;
            let salt = STANDARD.decode(&blob.salt).map_err(|_| VaultError::Crypto)?;
            Argon2::default().hash_password_into(passphrase.as_bytes(), &salt, &mut key).map_err(|_| VaultError::Crypto)?;
            let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| VaultError::Crypto)?;
            let nonce = STANDARD.decode(&blob.nonce).map_err(|_| VaultError::Crypto)?;
            let plain = cipher.decrypt(nonce.as_slice().into(), STANDARD.decode(&blob.ciphertext).map_err(|_| VaultError::Crypto)?.as_slice())
                .map_err(|_| VaultError::WrongPassphrase)?;
            let entries = serde_json::from_slice(&plain)?;
            Ok(Self { path, key, entries })
        } else {
            let mut salt = [0u8; 16];
            OsRng.fill_bytes(&mut salt);
            Argon2::default().hash_password_into(passphrase.as_bytes(), &salt, &mut key).map_err(|_| VaultError::Crypto)?;
            let vault = Self { path, key, entries: BTreeMap::new() };
            vault.persist()?;
            // Persist a salt-bearing empty blob.
            let cipher = Aes256Gcm::new_from_slice(&vault.key).map_err(|_| VaultError::Crypto)?;
            let mut nonce = [0u8; 12]; OsRng.fill_bytes(&mut nonce);
            let plain = serde_json::to_vec(&vault.entries)?;
            let ciphertext = cipher.encrypt((&nonce).into(), plain.as_slice()).map_err(|_| VaultError::Crypto)?;
            let blob = Blob { salt: STANDARD.encode(salt), nonce: STANDARD.encode(nonce), ciphertext: STANDARD.encode(ciphertext) };
            fs::write(&vault.path, serde_json::to_string_pretty(&blob)?)?;
            Ok(vault)
        }
    }

    fn persist(&self) -> Result<(), VaultError> {
        let existing: Blob = if self.path.exists() { serde_json::from_str(&fs::read_to_string(&self.path)?)? } else { return Ok(()) };
        let cipher = Aes256Gcm::new_from_slice(&self.key).map_err(|_| VaultError::Crypto)?;
        let mut nonce = [0u8; 12]; OsRng.fill_bytes(&mut nonce);
        let plain = serde_json::to_vec(&self.entries)?;
        let ciphertext = cipher.encrypt((&nonce).into(), plain.as_slice()).map_err(|_| VaultError::Crypto)?;
        let blob = Blob { salt: existing.salt, nonce: STANDARD.encode(nonce), ciphertext: STANDARD.encode(ciphertext) };
        fs::write(&self.path, serde_json::to_string_pretty(&blob)?)?;
        Ok(())
    }

    pub fn set(&mut self, provider: &str, secret: &str) -> Result<(), VaultError> {
        self.entries.insert(provider.into(), secret.into());
        self.persist()
    }

    pub fn get(&self, provider: &str) -> Option<&str> { self.entries.get(provider).map(String::as_str) }

    pub fn random_passphrase() -> String {
        let mut bytes = [0u8; 32];
        OsRng.fill_bytes(&mut bytes);
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn providers(&self) -> Vec<String> { self.entries.keys().cloned().collect() }
    pub fn redact(secret: &str) -> String { if secret.len() <= 6 { "***".into() } else { format!("{}...{}", &secret[..3], &secret[secret.len()-2..]) } }
}
