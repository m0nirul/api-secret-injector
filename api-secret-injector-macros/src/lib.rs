use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemStruct};

/// Attribute macro to declare a struct as holding API secrets.
///
/// This macro currently only passes through the input struct, but will
/// be extended in future commits to generate code for secret loading,
/// validation, and injection into web handlers.
///
/// # Examples
///
/// ```ignore
/// use api_secret_injector::secret;
/// use std::env;
///
/// #[secret]
/// struct MyAppSecrets {
///     // Future attributes will define how these are loaded
///     // #[env_var("MY_API_KEY")]
///     api_key: String,
///     // #[env_var("DB_CONNECTION_STRING")]
///     db_conn: String,
/// }
///
/// fn main() {
///     // let secrets = MyAppSecrets::load().expect("Failed to load secrets");
///     // println!("API Key loaded: {}", secrets.api_key);
/// }
/// ```
#[proc_macro_attribute]
pub fn secret(attr: TokenStream, item: TokenStream) -> TokenStream {
    // Parse the input tokens into a Rust struct item.
    // We do this to ensure valid Rust syntax and to prepare for future parsing.
    let input_struct = parse_macro_input!(item as ItemStruct);

    // Currently, the macro does not process 'attr' (attributes on the macro itself),
    // but it is available for future extensions like #[secret(prefix = "APP_")]
    let _ = attr;

    // For this initial version, we simply pass the original struct through.
    // Future commits will insert additional code (e.g., `impl SecretLoader for MyAppSecrets`).
    let output = quote! {
        #input_struct
    };

    output.into()
}
