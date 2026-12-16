//! OS Keychain secret storage (macOS Keychain & Windows Credential Manager).
//! All OAuth tokens, app-specific passwords, BYO-AI API keys, and DB encryption keys live here.

use diurn_core::SecretString;
use keyring::Entry;
use uuid::Uuid;

const SERVICE_NAME: &str = "app.diurn.calendar";

pub fn set_secret(key: &str, value: &SecretString) -> Result<(), String> {
    let entry = Entry::new(SERVICE_NAME, key).map_err(|e| e.to_string())?;
    entry
        .set_password(value.expose())
        .map_err(|e| e.to_string())
}

pub fn get_secret(key: &str) -> Result<Option<SecretString>, String> {
    let entry = Entry::new(SERVICE_NAME, key).map_err(|e| e.to_string())?;
    match entry.get_password() {
        Ok(pw) => Ok(Some(SecretString::new(pw))),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

#[allow(dead_code)] // Used by account sign-out (M3).
pub fn delete_secret(key: &str) -> Result<(), String> {
    let entry = Entry::new(SERVICE_NAME, key).map_err(|e| e.to_string())?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

/// Fetches or creates the 256-bit local database encryption key stored exclusively in the OS Keychain.
pub fn get_or_create_db_key() -> Result<SecretString, String> {
    if let Some(existing) = get_secret("db_master_key")? {
        return Ok(existing);
    }
    let generated = SecretString::new(format!(
        "{}{}",
        Uuid::now_v7().simple(),
        Uuid::now_v7().simple()
    ));
    set_secret("db_master_key", &generated)?;
    Ok(generated)
}
