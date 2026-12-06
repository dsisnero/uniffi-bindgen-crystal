//! Crystal bindings generator for UniFFI components.
//!
//! The generator is built on the uniffi 0.33 bindings IR pipeline:
//! metadata → initial IR → general IR → Crystal IR → rendered `.cr` files.

pub mod cli;
pub mod config;
pub mod gen_crystal;
pub mod pipeline;

use anyhow::Context;
use camino::{Utf8Path, Utf8PathBuf};
use clap::Parser;
use uniffi_bindgen::pipeline::initial;
use uniffi_bindgen::{BindgenLoader, BindgenPaths, GlobalConfig};

pub use anyhow::Result;

use cli::{Cli, Commands, StandardArgs};

pub fn main() -> Result<()> {
    match Cli::parse().command {
        generate @ Commands::Generate { .. } => {
            let (args, out_dir) = generate.resolve_generate()?;
            generate_bindings_from_args(args, &out_dir)
        }
        Commands::Inspect { args } => {
            let root = load_general_root(&args)?;
            println!("{root:#?}");
            Ok(())
        }
    }
}

/// Generate Crystal bindings from a library file, UDL file, or `src:[crate]`.
pub fn generate_bindings(source: &str, out_dir: &Utf8Path) -> Result<()> {
    let args = StandardArgs {
        source: Some(source.into()),
        ..StandardArgs::default()
    };
    generate_bindings_from_args(args, out_dir)
}

pub fn generate_bindings_from_args(args: StandardArgs, out_dir: &Utf8Path) -> Result<()> {
    let initial_root = load_initial_root(&args)?;
    let config = config::Config::from_toml(&args.config)?;
    gen_crystal::generate(initial_root, &config, out_dir, args.crate_filter.as_deref())
}

pub fn load_initial_root(args: &StandardArgs) -> Result<initial::Root> {
    let source = args.source_path()?;
    let mut paths = BindgenPaths::default();
    let metadata_result = paths.add_cargo_metadata_layer(uniffi_bindgen::CargoMetadataOptions {
        no_deps: args.metadata_no_deps,
        no_default_features: args.no_default_features,
        all_features: args.all_features,
        features: args.features.clone(),
    });
    // A compiled library carries its own metadata, so generation works outside
    // a Cargo project (for example from a language shard). Cargo metadata is
    // still required for `src:` and `.udl` sources, and supplies crate roots
    // for UDL metadata embedded in a library when they are available.
    match metadata_result {
        Ok(()) => {}
        Err(error) if source_needs_cargo_metadata(source) => return Err(error),
        Err(_) => {}
    }

    // `--config` is used for two shapes:
    //   - `[bindings.crystal]` overrides (our Config), and
    //   - upstream's global config (`[defaults]`, `[crates.*]`, `[crate-roots]`).
    // Only hand the latter to `GlobalConfig` so flat files don't emit a warning.
    let global_config = match &args.config {
        Some(path) if is_global_config(path)? => {
            let (config, crate_roots_layer) = GlobalConfig::from_file(path)?;
            if let Some(layer) = crate_roots_layer {
                paths.add_layer(layer);
            }
            config
        }
        _ => GlobalConfig::default(),
    };

    let loader = BindgenLoader::new(paths, global_config).with_target(args.target.clone());
    let metadata = loader
        .load_metadata(source)
        .with_context(|| format!("loading metadata from '{source}'"))?;
    loader.load_pipeline_initial_root(source, metadata)
}

/// True for sources that are resolved through `cargo metadata`.
pub fn source_needs_cargo_metadata(source: &Utf8Path) -> bool {
    source.as_str().starts_with("src:") || source.extension() == Some("udl")
}

fn is_global_config(path: &camino::Utf8Path) -> Result<bool> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading config file '{path}'"))?;
    let value: toml::Value =
        toml::from_str(&text).with_context(|| format!("parsing config file '{path}'"))?;
    Ok(value.get("defaults").is_some()
        || value.get("crates").is_some()
        || value.get("crate-roots").is_some())
}

pub fn load_general_root(args: &StandardArgs) -> Result<pipeline::Root> {
    let initial_root = load_initial_root(args)?;
    let mut root = pipeline::pipeline().execute(initial_root)?;
    if let Some(crate_filter) = args.crate_filter.as_deref() {
        pipeline::filter_namespaces(&mut root, crate_filter)?;
    }
    Ok(root)
}

/// Convenience wrapper used by tests: source and out dir as strings.
pub fn generate_to_dir(source: impl AsRef<str>, out_dir: impl AsRef<str>) -> Result<()> {
    generate_bindings(
        source.as_ref(),
        Utf8PathBuf::from(out_dir.as_ref()).as_path(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cargo_metadata_is_required_for_source_and_udl_only() {
        assert!(source_needs_cargo_metadata(Utf8Path::new("src:mylib")));
        assert!(source_needs_cargo_metadata(Utf8Path::new("defs.udl")));
        assert!(!source_needs_cargo_metadata(Utf8Path::new(
            "libmylib.dylib"
        )));
        assert!(!source_needs_cargo_metadata(Utf8Path::new("libmylib.so")));
    }
}
