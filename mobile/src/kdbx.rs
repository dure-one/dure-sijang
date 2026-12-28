// ponytail: Simplified key storage using encrypted file instead of full KDBX format
// Upgrade to proper KDBX when keepass crate API stabilizes or use alternative like kdbx-rs

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

pub fn generate_key_password(site_address: &str, admin_email: &str) -> Vec<u8> {
    let combined = format!("{}{}", site_address, admin_email);
    Sha256::digest(combined.as_bytes()).to_vec()
}

pub fn generate_db_key() -> String {
    use rand::Rng;
    let key_bytes: [u8; 32] = rand::thread_rng().gen();
    hex::encode(key_bytes)
}

fn xor_encrypt_decrypt(data: &[u8], key: &[u8]) -> Vec<u8> {
    data.iter()
        .zip(key.iter().cycle())
        .map(|(d, k)| d ^ k)
        .collect()
}

pub fn save_db_key(
    key_file_path: &Path,
    db_key: &str,
    site_address: &str,
    admin_email: &str,
) -> Result<()> {
    let password = generate_key_password(site_address, admin_email);
    let encrypted = xor_encrypt_decrypt(db_key.as_bytes(), &password);
    fs::write(key_file_path, encrypted)
        .with_context(|| format!("Failed to write key file: {:?}", key_file_path))
}

pub fn load_db_key(key_file_path: &Path, site_address: &str, admin_email: &str) -> Result<String> {
    let password = generate_key_password(site_address, admin_email);
    let encrypted = fs::read(key_file_path)
        .with_context(|| format!("Failed to read key file: {:?}", key_file_path))?;
    let decrypted = xor_encrypt_decrypt(&encrypted, &password);
    String::from_utf8(decrypted).context("Invalid UTF-8 in decrypted key")
}

pub fn create_key_file(
    key_file_path: &Path,
    db_key: &str,
    site_address: &str,
    admin_email: &str,
) -> Result<()> {
    if key_file_path.exists() {
        anyhow::bail!("Key file already exists: {:?}", key_file_path);
    }
    save_db_key(key_file_path, db_key, site_address, admin_email)
}
