/// A wrapper struct for a secret value, ensuring it's always treated as such.
///
/// This struct provides a type-safe way to represent and inject secret values
/// into application handlers. The inner value `T` is typically a `String`
/// or a parsed type (e.g., `i32`, `bool`, custom structs).
///
/// By deriving `Clone`, `Secret<T>` instances can be easily duplicated
/// when passed by value into multiple handlers or middleware without
/// requiring explicit cloning at each call site.
#[derive(Debug, Clone)]
pub struct Secret<T>(pub T);

impl<T> Secret<T> {
    /// Creates a new `Secret` instance with the given value.
    pub fn new(value: T) -> Self {
        Secret(value)
    }

    /// Consumes the `Secret` wrapper and returns the inner value.
    pub fn into_inner(self) -> T {
        self.0
    }

    /// Borrows the inner value.
    pub fn inner(&self) -> &T {
        &self.0
    }

    /// Mutably borrows the inner value.
    pub fn inner_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

// Basic Display implementation for convenient debugging, though generally
// secrets should not be printed directly in production logs.
impl<T: std::fmt::Display> std::fmt::Display for Secret<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // In a real application, consider redacting sensitive data here
        // or using a dedicated `SecretDisplay` trait that redacts by default.
        write!(f, "***") // Default to redacting output for security
    }
}
