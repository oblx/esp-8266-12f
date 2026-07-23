//! FFI bindings to ESP8266 Non-OS SDK.
//!
//! Types in ffi_types, extern declarations + constants in ffi_sdk.

pub mod ffi_types;
pub mod ffi_sdk;

pub use ffi_types::*;
pub use ffi_sdk::*;
