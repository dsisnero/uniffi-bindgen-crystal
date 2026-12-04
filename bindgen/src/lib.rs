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
    let mut paths = BindgenPaths::default();
    paths.add_cargo_metadata_layer(uniffi_bindgen::CargoMetadataOptions {
        no_deps: args.metadata_no_deps,
        no_default_features: args.no_default_features,
        all_features: args.all_features,
        features: args.features.clone(),
    })?;

    let global_config = if let Some(path) = &args.config {
        let (config, crate_roots_layer) = GlobalConfig::from_file(path)?;
        if let Some(layer) = crate_roots_layer {
            paths.add_layer(layer);
        }
        config
    } else {
        GlobalConfig::default()
    };

    let source = args.source_path()?;
    let loader = BindgenLoader::new(paths, global_config).with_target(args.target.clone());
    let metadata = loader
        .load_metadata(source)
        .with_context(|| format!("loading metadata from '{source}'"))?;
    loader.load_pipeline_initial_root(source, metadata)
}

pub fn load_general_root(args: &StandardArgs) -> Result<pipeline::Root> {
    let initial_root = load_initial_root(args)?;
    let mut root = pipeline::pipeline().execute(initial_root)?;
    if let Some(crate_filter) = args.crate_filter.as_deref() {
        root.namespaces
            .retain(|_, ns| ns.crate_name == crate_filter.replace('-', "_"));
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
