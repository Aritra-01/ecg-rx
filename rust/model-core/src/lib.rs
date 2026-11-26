//! The ported ECG signal model as plain Rust.
//!
//! The modules are the bridge crate's own files, included by path rather than
//! copied: there is exactly one source of truth for the port, and rust-anything
//! keeps operating on it inside `rust/model-rs`. Only that crate's wasm-bindgen
//! glue is left out here, because two bridge crates in one binary export the same
//! JavaScript names and wasm-bindgen refuses to link them together.

#[path = "../../model-rs/src/js.rs"]
pub mod js;

#[path = "../../model-rs/src/port.rs"]
pub mod port;
