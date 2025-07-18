# api-secret-injector

A Rust library for securely and type-safely injecting API secrets into web handlers.

`api-secret-injector` aims to provide a robust and easy-to-use solution for managing sensitive API secrets within Rust web applications. By leveraging custom attribute macros and a flexible secret loading mechanism, it helps developers enforce best practices for secret handling and avoid common pitfalls.

## Features

*   **Declarative Secret Definition**: Define your required API secrets using a simple, custom attribute macro (`#[secret("ENV_VAR_NAME")]`). This makes your secret dependencies explicit and easy to understand.
*   **Automatic Loading**: Seamlessly loads secret values from standard sources like `.env` files (using `dotenv`) and environment variables. This ensures your application can run consistently across different environments.
*   **Compile-time and Runtime Validation**: The library performs checks at both compile-time (where possible, via the macro) and runtime to ensure that all declared and required secrets are present and meet basic validity criteria before your application starts handling requests.
*   **Framework-Agnostic Integration**: Designed with flexibility in mind, `api-secret-injector` can be integrated into any Rust web framework. Specific adapters for popular frameworks (like `actix-web`, `warp`, `axum`) can be developed to provide even more seamless integration.
*   **Type-Safe Injection**: Secrets are injected directly into handler function arguments as type-safe wrappers (`Secret<MyApiKey>`), preventing accidental misuse and improving code readability and maintainability.

## Getting Started

### 1. Add to your `Cargo.toml`

```toml
[dependencies]
api-secret-injector = "0.1.0"
api-secret-injector-macros = "0.1.0" # Required for the `#[secret]` macro

# Optional: for .env file support
dotenv = "0.15"
```

### 2. Define your Secrets

Use the `#[secret]` attribute macro to declare your secrets. Each secret struct wraps a specific type (e.g., `String`) and is associated with an environment variable name.

```rust
use api_secret_injector_macros::secret;

#[secret("MY_API_KEY")]
struct MyApiKey(String);

#[secret("DATABASE_URL")]
struct DatabaseUrl(String);
```

### 3. Load Secrets

Initialize a `SecretProvider` (e.g., `EnvSecretProvider`) which will attempt to load secrets from your `.env` file and environment variables.

```rust
use api_secret_injector::EnvSecretProvider;

// Loads secrets from .env file and environment variables
let provider = EnvSecretProvider::new().expect("Failed to initialize secret provider");

// You can then retrieve individual secrets
let api_key = provider.get_secret::<MyApiKey>()
    .expect("MY_API_KEY not found or invalid");
```

### 4. Inject into Handlers (Conceptual)

Integrating with your web framework will involve a mechanism to resolve `Secret<T>` arguments for your handlers. While framework-specific adapters might simplify this, the core idea is to retrieve the `Secret` instances from your `SecretProvider` and pass them to your handler functions.

```rust
use api_secret_injector::Secret;
// Assuming `MyApiKey` and `DatabaseUrl` are defined as above

async fn protected_handler(api_key: Secret<MyApiKey>, db_url: Secret<DatabaseUrl>) -> String {
    format!("Accessed with API Key: {} and DB URL length: {}", api_key.get().0, db_url.get().0.len())
}

// In a real application, your web framework would handle injecting these.
// For example, using Actix-web's `FromRequest` trait or Axum's extractors.
```

## How it Works

1.  **Macro Expansion**: The `#[secret]` macro generates the necessary boilerplate code for your secret type, implementing traits that allow the `SecretProvider` to discover and load it.
2.  **Secret Provider**: The `SecretProvider` trait defines how secrets are retrieved. The `EnvSecretProvider` implementation reads from `std::env::var` and can optionally load `.env` files using `dotenv`.
3.  **Type-Safety**: By wrapping raw `String` values in custom `Secret<T>` types, the library ensures that secrets are handled explicitly and are not accidentally exposed or misused.

## Contributing

Contributions are welcome! Please feel free to open issues or submit pull requests.
