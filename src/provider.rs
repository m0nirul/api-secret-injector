use std::collections::HashMap;
use std::env;

use crate::secret::SecretString;

/// Provides access to loaded API secrets.
///
/// `SecretProvider` is responsible for loading secret values from various sources,
/// primarily `.env` files and environment variables. It collects all available
/// environment variables into an internal map, with environment variables taking
/// precedence over values loaded from `.env` files.
///
/// Secrets are retrieved as `SecretString` instances, which offer redacted `Debug`
/// and `Display` implementations for safety.
pub struct SecretProvider {
    secrets: HashMap<String, String>,
}

impl SecretProvider {
    /// Creates a new `SecretProvider` instance by loading secrets.
    ///
    /// This method performs the following steps:
    /// 1. Attempts to load environment variables from a `.env` file in the current
    ///    directory (or parent directories), ignoring any errors.
    /// 2. Collects all currently set environment variables.
    /// 3. Stores them in an internal `HashMap` for efficient retrieval.
    pub fn new() -> Self {
        // Load environment variables from .env file, if present.
        // Errors are ignored as it's optional for .env to exist.
        dotenv::dotenv().ok();

        let mut secrets = HashMap::new();

        // Load all environment variables into the map.
        // Existing env vars will override those loaded from .env if keys conflict.
        for (key, value) in env::vars() {
            secrets.insert(key, value);
        }

        SecretProvider { secrets }
    }

    /// Retrieves a secret by its key.
    ///
    /// Returns `Some(SecretString)` if the secret is found, `None` otherwise.
    /// The `SecretString` wrapper ensures that the secret's value is redacted
    /// in `Debug` and `Display` outputs.
    pub fn get(&self, key: &str) -> Option<SecretString> {
        self.secrets.get(key).map(|s| SecretString::from(s.clone()))
    }

    /// Retrieves a secret by its key, returning a reference to the raw string.
    ///
    /// This method provides direct access to the `str` representation of the secret.
    /// Use with caution, as it bypasses the `SecretString`'s redaction safety for printing.
    /// Returns `Some(&str)` if the secret is found, `None` otherwise.
    pub fn get_raw(&self, key: &str) -> Option<&str> {
        self.secrets.get(key).map(|s| s.as_str())
    }
}

impl Default for SecretProvider {
    /// Creates a new `SecretProvider` instance using the default loading mechanism.
    fn default() -> Self {
        Self::new()
    }
}
