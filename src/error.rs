use thiserror::Error;

/// Represents errors that can occur during secret injection.
#[derive(Debug, PartialEq, Error)]
pub enum SecretInjectorError {
    /// A required secret was not found in any provider.
    #[error("Missing required secret: {0}")]
    MissingSecret(String),

    /// A secret was found but its format was invalid for the expected type.
    #[error("Invalid format for secret '{0}': {1}")]
    InvalidSecretFormat(String, String),

    /// An error occurred while accessing environment variables.
    #[error("Environment variable error for '{0}': {1}")]
    EnvironmentError(String, #[source] std::env::VarError),

    /// A custom error from a secret provider.
    #[error("Secret provider error: {0}")]
    ProviderError(String),

    /// An internal error during attribute macro processing or validation.
    #[error("Internal processing error: {0}")]
    InternalError(String),

    /// Other generic errors.
    #[error("An unexpected error occurred: {0}")]
    Other(String),
}

impl From<std::env::VarError> for SecretInjectorError {
    fn from(err: std::env::VarError) -> Self {
        SecretInjectorError::EnvironmentError("<unknown>".to_string(), err)
    }
}
