use keyring::Entry;

const SERVICE: &str = "com.receipttracker.app";
const ACCOUNT: &str = "gemini_api_key";

fn entry() -> keyring::Result<Entry> {
    Entry::new(SERVICE, ACCOUNT)
}

pub fn set_api_key(key: &str) -> keyring::Result<()> {
    entry()?.set_password(key)
}

pub fn get_api_key() -> Option<String> {
    match entry().and_then(|e| e.get_password()) {
        Ok(k) if !k.trim().is_empty() => Some(k),
        _ => None,
    }
}

pub fn has_api_key() -> bool {
    get_api_key().is_some()
}
