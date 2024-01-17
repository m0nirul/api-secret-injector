# api-secret-injector

A Rust library designed to streamline the secure and type-safe injection of API secrets and sensitive configuration into web handlers. It simplifies loading, validating, and providing essential environment-specific values to your application.

## Features (Planned)

*   **Declarative Secret Definition**: Define secrets using custom attribute macros (via a companion crate).
*   **Automatic Loading**: Seamlessly load secrets from `.env` files and environment variables.
*   **Compile-time & Runtime Validation**: Ensure required secrets are present and valid.
*   **Framework-Agnostic**: Designed for broad compatibility, with specific adapters for common web frameworks to follow.
*   **Type-Safe Injection**: Inject secret values directly into handler function arguments.

## Installation

Add `api-secret-injector` to your `Cargo.toml`:

```bash
cargo add api-secret-injector
```

## Usage

Below is a basic example demonstrating how to define and load an `ApiKey` secret. The full power of declarative macros and automatic injection will be introduced in future updates, likely via a companion `api-secret-injector-macros` crate.

First, create a `.env` file in your project root (e.g., `api-secret-injector/.env`):

```dotenv
API_KEY=your_super_secret_api_key_123
DATABASE_URL="postgres://user:pass@host:5432/db"
```

Then, define and load your secret in your Rust application. For instance, you could create `examples/basic_api_key_loading.rs`:

```rust
use api_secret_injector::Secret;
use api_secret_injector::secret::ApiKey;

#[tokio::main]
async fn main() -> Result<(), api_secret_injector::error::SecretInjectorError> {
    // Initialize tracing for better logging (optional but recommended)
    tracing_subscriber::fmt::init();

    match ApiKey::load().await {
        Ok(api_key) => {
            tracing::info!("API Key loaded successfully: ****{}", &api_key.0[api_key.0.len().min(4)..]);
            // In a real application, you'd use api_key.0 here, e.g., to configure a client.
        }
        Err(e) => {
            tracing::error!("Failed to load API Key: {}", e);
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}
```

To run this example:

```bash
cargo run --example basic_api_key_loading
```

## License

This project is licensed under either of

*   Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
*   MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
