//! # api-secret-injector
//! A Rust library for securely and type-safely injecting API secrets into web handlers.
//! 
//! `api-secret-injector` simplifies the process of managing and injecting application secrets
//! into your web handlers. It allows you to define your secrets declaratively, automatically
//! load them from `.env` files or environment variables, and ensures type-safe access
//! within your functions.
//! 
//! ## Features
//! 
//! -   **Declarative Secret Definition**: Define secrets using a custom attribute macro (`#[secret]`).
//! -   **Automatic Loading**: Secrets are automatically loaded from `.env` files and environment variables.
//! -   **Compile-time & Runtime Validation**: Ensures all required secrets are present and valid.
//! -   **Type-Safe Injection**: Secret values are injected directly into handler function arguments
//!     with their declared types.
//! -   **Framework Agnostic**: Designed to be integrated with any web framework, with optional
//!     adapters for common ones (e.g., `actix-web`, `warp`, `axum`).
//! 
//! ## Quick Start
//! 
//! 1.  **Define your secrets**: Use the `#[secret]` macro to declare your secret types.
//! 2.  **Load secrets**: Utilize a `SecretProvider` to load secrets from your environment.
//! 3.  **Inject into handlers**: Integrate with your web framework to inject these secrets
//!     into your handler functions.
//! 
//! ### Example (Conceptual)
//! 
//! ```ignore
//! use api_secret_injector::{Secret, SecretProvider, EnvSecretProvider, Error};
//! use api_secret_injector_macros::secret;
//! 
//! #[secret("MY_API_KEY")]
//! struct MyApiKey(String);
//! 
//! #[secret("DB_PASSWORD")]
//! struct DbPassword(String);
//! 
//! async fn my_handler(api_key: Secret<MyApiKey>, db_password: Secret<DbPassword>) -> Result<String, Error> {
//!     println!("API Key: {}", api_key.get().0);
//!     println!("DB Password Length: {}", db_password.get().0.len());
//!     Ok("Secrets processed!".to_string())
//! }
//! 
//! fn main() -> Result<(), Error> {
//!     // In a real application, you'd integrate this with your web framework's startup.
//!     let provider = EnvSecretProvider::new().expect("Failed to initialize secret provider");
//!     let api_key = provider.get_secret::<MyApiKey>()?;
//!     let db_password = provider.get_secret::<DbPassword>()?;
//! 
//!     // Imagine injecting these into `my_handler`
//!     // my_handler(api_key, db_password);
//! 
//!     Ok(())
//! }
//! ```
//! 
//! ## Modules
//! 
//! -   [`secret`]: Defines the core `Secret` wrapper type and the `#[secret]` attribute macro.
//! -   [`provider`]: Provides traits and implementations for loading secrets from various sources.
//! -   [`error`]: Custom error types for the library.

mod error;
mod secret;
mod provider;

pub use error::Error;
pub use secret::Secret;
pub use provider::SecretProvider;
pub use provider::EnvSecretProvider; // Assuming this is the primary concrete provider

// Re-export the macro for convenience
pub use api_secret_injector_macros::secret;
