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
        out_dir: Utf8PathBuf,
    },

    /// Print the general IR for the source (debugging aid)
    Inspect {
        #[clap(flatten)]
        args: StandardArgs,
    },
}

#[derive(Args, Default)]
pub struct StandardArgs {
    /// Source to generate bindings from.
    ///
    /// Possible values:
    ///
    /// * Path to a library file
    /// * Path to a UDL file
    /// * `src:[crate-name]` to generate from Rust sources
    pub source: Utf8PathBuf,

    /// Limit binding generation to a single crate.
    #[clap(long = "crate")]
    pub crate_filter: Option<String>,

    /// Path to an optional uniffi config file.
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
