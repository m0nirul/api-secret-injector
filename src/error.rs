use std::fmt;

/// Represents an error that can occur during secret loading or validation.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A required environment variable was not found.
    EnvVarNotFound(String),
    /// A secret failed validation.
    ValidationFailed(String),
    /// An internal error occurred.
    Internal(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::EnvVarNotFound(name) => write!(f, "Environment variable '{}' not found", name),
            Error::ValidationFailed(reason) => write!(f, "Secret validation failed: {}", reason),
            Error::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::env::VarError> for Error {
    fn from(err: std::env::VarError) -> Self {
        match err {
            std::env::VarError::NotPresent(name) => Error::EnvVarNotFound(name),
            std::env::VarError::NotUnicode(_) => Error::Internal("Environment variable contained non-unicode characters".to_string()),
        }
    }
}
