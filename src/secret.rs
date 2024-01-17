//! Core traits and types for defining and loading secrets.

use crate::error::SecretInjectorError;
use tracing::{debug, error};

/// A trait for types that can be loaded as secrets from the environment.
///
/// Implementors of this trait define how to retrieve and validate their secret
/// value from environment variables or .env files.
#[async_trait::async_trait]
pub trait Secret: Sized + Send + Sync {
    /// Returns the name of the environment variable this secret expects.
    fn name() -> &'static str;

    /// Loads the secret from the environment (e.g., from `.env` file or system environment variables).
    ///
    /// This method will attempt to load a `.env` file if present, then look for
    /// the environment variable specified by `Self::name()`.
    async fn load() -> Result<Self, SecretInjectorError>;
}

/// A simple example secret representing an API key.
///
/// This struct holds a sensitive API key as a `String`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]
pub struct ApiKey(pub String);

#[async_trait::async_trait]
impl Secret for ApiKey {
    fn name() -> &'static str {
        "API_KEY"
    }

    async fn load() -> Result<Self, SecretInjectorError> {
        debug!("Attempting to load secret: {}", Self::name());
        
        // Load .env file. dotenvy::dotenv() returns Ok(PathBuf) if successful,
        // or Err(dotenvy::Error) if not found or other issues. We ignore the path
        // but log any error if loading fails, as not finding a .env file is often optional.
        match dotenvy::dotenv() {
            Ok(path) => debug!(".env file loaded from: {:?}", path),
            Err(e) => {
                // Only log non-NotFound errors as critical.
                if !matches!(e, dotenvy::Error::Io(ref io_err) if io_err.kind() == std::io::ErrorKind::NotFound) {
                    error!("Failed to load .env file: {}", e);
                }
            }
        }

        std::env::var(Self::name())
            .map_err(|_| SecretInjectorError::EnvVarNotFound(Self::name().to_string()))
            .and_then(|value| {
                if value.is_empty() {
                    Err(SecretInjectorError::EnvVarNotFound(Self::name().to_string()))
                } else {
                    debug!("Secret '{}' loaded successfully.", Self::name());
                    Ok(ApiKey(value))
                }
            })
    }
}

// TODO: Add more example secret types (e.g., DatabaseUrl, JwtSecret, etc.)
