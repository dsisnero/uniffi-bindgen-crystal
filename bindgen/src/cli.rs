use anyhow::{bail, Result};
use camino::Utf8PathBuf;
use clap::{Args, Parser, Subcommand};

/// Generate Crystal bindings for UniFFI components.
#[derive(Parser)]
#[clap(name = "uniffi-bindgen-crystal")]
#[clap(version)]
#[clap(propagate_version = true)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Generate Crystal bindings
    Generate {
        #[clap(flatten)]
        args: StandardArgs,

        /// Directory in which to write generated files.
        #[clap(value_name = "OUT_DIR")]
        out_dir: Option<Utf8PathBuf>,

        /// Path to a compiled library (alternative to the SOURCE positional).
        #[clap(long = "library", value_name = "PATH")]
        library: Option<Utf8PathBuf>,

        /// Directory in which to write generated files (alternative to OUT_DIR).
        #[clap(long = "out-dir", value_name = "DIR")]
        out_dir_flag: Option<Utf8PathBuf>,
    },

    /// Print the general IR for the source (debugging aid)
    Inspect {
        #[clap(flatten)]
        args: StandardArgs,
    },
}

impl Commands {
    /// Resolve `--library`/`--out-dir` against the positional forms.
    pub fn resolve_generate(self) -> Result<(StandardArgs, Utf8PathBuf)> {
        match self {
            Commands::Generate {
                mut args,
                out_dir,
                library,
                out_dir_flag,
            } => {
                if library.is_some() && args.source.is_some() {
                    bail!("pass either the SOURCE positional or --library, not both");
                }
                if let Some(library) = library {
                    args.source = Some(library);
                }
                let Some(source) = args.source.clone() else {
                    bail!("a source library, UDL file or src:<crate> is required");
                };
                args.source = Some(source);

                let out_dir = match (out_dir_flag, out_dir) {
                    (Some(_), Some(_)) => bail!("pass either OUT_DIR or --out-dir, not both"),
                    (Some(flag), None) => flag,
                    (None, Some(dir)) => dir,
                    (None, None) => bail!("an output directory is required"),
                };
                Ok((args, out_dir))
            }
            Commands::Inspect { .. } => unreachable!("inspect does not generate bindings"),
        }
    }
}

#[derive(Args, Default, Clone)]
pub struct StandardArgs {
    /// Source to generate bindings from.
    ///
    /// Possible values:
    ///
    /// * Path to a library file
    /// * Path to a UDL file
    /// * `src:[crate-name]` to generate from Rust sources
    #[clap(value_name = "SOURCE")]
    pub source: Option<Utf8PathBuf>,

    /// Limit binding generation to a single crate.
    #[clap(long = "crate")]
    pub crate_filter: Option<String>,

    /// Path to an optional uniffi config file.
    ///
    /// Accepts either `[bindings.crystal]` overrides or upstream's global
    /// `[defaults]` / `[crates.*]` / `[crate-roots]` format.
    #[clap(long, short)]
    pub config: Option<Utf8PathBuf>,

    /// Exclude dependencies when running "cargo metadata".
    #[clap(long)]
    pub metadata_no_deps: bool,

    /// Features to enable when generating from Rust sources.
    #[clap(short, long)]
    pub features: Vec<String>,

    /// Enable all features.
    #[clap(long)]
    pub all_features: bool,

    /// Don't auto-enable default features.
    #[clap(long)]
    pub no_default_features: bool,

    /// Target triple to use when generating from Rust sources.
    #[clap(long)]
    pub target: Option<String>,
}

impl StandardArgs {
    pub fn source_path(&self) -> Result<&camino::Utf8Path> {
        self.source
            .as_deref()
            .ok_or_else(|| anyhow::anyhow!("a source library, UDL file or src:<crate> is required"))
    }
}
