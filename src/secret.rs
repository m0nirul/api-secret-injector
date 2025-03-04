use std::fmt::{self, Debug, Display};
use std::ops::Deref;

/// A wrapper around `String` for sensitive information.
///
/// It prevents accidental logging by redacting its content in `Debug` and `Display`
/// implementations. Access to the inner string should be explicit using `deref()`
/// or by consuming it with `into_inner()`.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SecretString(String);

impl SecretString {
    /// Creates a new `SecretString` from a `String`.
    pub fn new(value: String) -> Self {
        SecretString(value)
    }

    /// Consumes `SecretString` and returns the inner `String`.
    pub fn into_inner(self) -> String {
        self.0
    }

    /// Returns a reference to the inner `str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for SecretString {
    fn from(value: String) -> Self {
        SecretString(value)
    }
}

impl From<&str> for SecretString {
    fn from(value: &str) -> Self {
        SecretString(value.to_string())
    }
}

// Redact in Debug output to prevent accidental logging of sensitive data.
impl Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("******SECRET******")
    }
}

// Redact in Display output to prevent accidental logging of sensitive data.
impl Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("******SECRET******")
    }
}

// Allow dereferencing to String for convenient but explicit access to the inner value.
impl Deref for SecretString {
    type Target = String;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
