//! `api-secret-injector` is a Rust library for securely and type-safely injecting API secrets into web handlers.
//! 
//! This library provides a declarative way to define secrets using custom attribute macros, 
//! automatically loads them from .env files and environment variables, and ensures 
//! compile-time and runtime validation for required secrets.
//! It aims for framework-agnostic integration with adapters for common web frameworks.

pub mod error;
pub mod secret;

pub use error::Error;
