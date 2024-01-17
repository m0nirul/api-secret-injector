//! Custom error types for the `api-secret-injector` library.

use thiserror::Error;

/// Represents all possible errors that can occur during secret loading and injection.
#[derive(Debug, Error)]
pub enum SecretInjectorError {
    /// An environment variable was not found or was empty.
    #[error("Environment variable '{0}' not found or empty.")]
    EnvVarNotFound(String),

    /// Failed to parse a secret value from its string representation.
    #[error("Failed to parse secret value for '{0}': {1}")]
    ParseError(String, String),

    /// An I/O error occurred, typically when loading a .env file.
    #[error(transparent)]
    Io(#[from] std::io::Error),

    /// An error occurred during .env file processing (e.g., file not found, permission denied).
    #[error(transparent)]
    Dotenvy(#[from] dotenvy::Error),

    /// Catch-all for other unexpected errors.
    #[error("An unexpected error occurred: {0}")]
    Other(String),
}
