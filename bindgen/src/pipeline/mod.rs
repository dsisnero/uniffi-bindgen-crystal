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

/// Restrict the root to what `--crate` selects.
///
/// The filter is matched against both the namespace name and the Rust crate
/// name (`uniffi_ext_one`), with dashes normalized to underscores so Cargo
/// package names work when they match the library name. Failing to match is an
/// error rather than an empty output directory.
pub fn filter_namespaces(root: &mut Root, filter: &str) -> anyhow::Result<()> {
    let normalized = filter.replace('-', "_");
    let available: Vec<String> = root
        .namespaces
        .values()
        .map(|namespace| namespace.crate_name.clone())
        .collect();
    root.namespaces
        .retain(|name, namespace| namespace.crate_name == normalized || name == &normalized);
    if root.namespaces.is_empty() && !available.is_empty() {
        let mut available = available;
        available.sort();
        anyhow::bail!(
            "no namespace matched --crate '{filter}'; available crates: {}",
            available.join(", ")
        );
    }
    Ok(())
}
