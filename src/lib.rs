//! `api-secret-injector` is a Rust library for securely and type-safely injecting
//! API secrets into web handlers.
//!
//! This library aims to streamline the process of managing and providing secrets
//! to your application logic, with a focus on compile-time validation and runtime
//! safety.

pub mod error;
pub mod secret;
pub mod provider;

pub use error::{SecretError, Result};
pub use secret::{SecretString};
pub use provider::SecretProvider;

// Re-export the proc-macro crate for convenient use in the main crate
#[cfg(feature = "macros")] // This feature might be added later, or directly depend
#[doc(hidden)]
pub use api_secret_injector_macros::secret;
