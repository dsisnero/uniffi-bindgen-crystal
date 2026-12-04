//! Crystal-specific projection of the UniFFI general IR.
//!
//! The general IR already resolves FFI function names, FFI definitions and
//! checksums. This module adds the naming and type-mapping helpers the Crystal
//! renderer needs, mirroring how `uniffi-bindgen-kotlin-jni` maps
//! `general::Root` into its own language IR.

pub mod ffi;
pub mod names;
pub mod types;

pub use uniffi_bindgen::pipeline::general::*;
use uniffi_pipeline::Pipeline;

/// General IR pipeline, configured for the `[bindings.crystal]` config key.
pub fn pipeline() -> Pipeline<uniffi_bindgen::pipeline::initial::Root, Root> {
    uniffi_bindgen::pipeline::general::pipeline("crystal")
}
