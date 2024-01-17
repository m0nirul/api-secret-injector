#![doc = "A Rust library for securely and type-safely injecting API secrets into web handlers."]
#![warn(missing_docs, rust_2018_idioms, clippy::all)]

pub mod error;
pub mod secret;

pub use error::SecretInjectorError;
pub use secret::Secret;

/// A specialized `Result` type for secret injection operations.
pub type Result<T> = std::result::Result<T, SecretInjectorError>;
