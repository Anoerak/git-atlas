use std::collections::HashMap;
use std::fmt;
use std::sync::Mutex;

/// Why a token could not be read, kept or removed. The words are the store's own and never hold the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenStoreError(pub String);

impl fmt::Display for TokenStoreError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.0)
    }
}

impl std::error::Error for TokenStoreError {}

/// Where the sign-in token lives: the Secret Service in the app, memory in tests, never a file. One token per host. A call may wait for
/// the user to unlock the keyring, so it belongs on a worker thread.
pub trait TokenStore: Send + Sync {
    /// `Ok(None)` is a store that works and holds nothing for the host; an error is a store that could not be asked.
    fn read(&self, host: &str) -> Result<Option<String>, TokenStoreError>;
    fn save(&self, host: &str, token: &str) -> Result<(), TokenStoreError>;
    /// Removing what is not there is not an error.
    fn delete(&self, host: &str) -> Result<(), TokenStoreError>;
}

#[derive(Default)]
pub struct MemoryTokenStore(Mutex<HashMap<String, String>>);

impl MemoryTokenStore {
    pub fn new() -> Self {
        Self::default()
    }

    fn tokens(&self) -> std::sync::MutexGuard<'_, HashMap<String, String>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

impl TokenStore for MemoryTokenStore {
    fn read(&self, host: &str) -> Result<Option<String>, TokenStoreError> {
        Ok(self.tokens().get(host).cloned())
    }

    fn save(&self, host: &str, token: &str) -> Result<(), TokenStoreError> {
        self.tokens().insert(host.to_string(), token.to_string());
        Ok(())
    }

    fn delete(&self, host: &str) -> Result<(), TokenStoreError> {
        self.tokens().remove(host);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_is_kept_per_host_replaced_by_a_new_one_and_removed() {
        let store = MemoryTokenStore::new();
        assert_eq!(store.read("github.com"), Ok(None));
        store.save("github.com", "one").unwrap();
        store.save("ghe.example.com", "two").unwrap();
        store.save("github.com", "three").unwrap();
        assert_eq!(store.read("github.com"), Ok(Some("three".into())));
        assert_eq!(store.read("ghe.example.com"), Ok(Some("two".into())));
        store.delete("github.com").unwrap();
        store.delete("github.com").unwrap();
        assert_eq!(store.read("github.com"), Ok(None));
        assert_eq!(store.read("ghe.example.com"), Ok(Some("two".into())));
    }

    #[test]
    fn the_error_says_what_the_store_said() {
        assert_eq!(TokenStoreError("the keyring is locked".into()).to_string(), "the keyring is locked");
    }
}
