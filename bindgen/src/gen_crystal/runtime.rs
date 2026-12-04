//! Emit the shared `uniffi_runtime.cr` file.

use anyhow::Result;
use camino::Utf8Path;

/// The runtime is checked in at the repository root and embedded at build time,
/// so the shard and the generated output can never drift apart.
pub const RUNTIME: &str = include_str!("../../../runtime/uniffi_runtime.cr");

pub fn write(out_dir: &Utf8Path) -> Result<()> {
    std::fs::write(out_dir.join("uniffi_runtime.cr"), RUNTIME)?;
    Ok(())
}
