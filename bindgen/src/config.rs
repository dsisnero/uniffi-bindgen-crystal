//! `[bindings.crystal]` section of `uniffi.toml`.

use anyhow::{Context, Result};
use camino::Utf8Path;
use serde::{Deserialize, Serialize};

/// Crystal bindings configuration.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Crystal module name for a namespace. Defaults to the UpperCamelCase
    /// namespace name.
    pub module_name: Option<String>,
    /// Overrides the library passed to `@[Link(...)]`.
    pub cdylib_name: Option<String>,
    /// Skip emitting contract-version and checksum verification.
    pub omit_checksums: bool,
    /// Rename generated types, keyed by namespace then original name.
    pub rename: std::collections::HashMap<String, std::collections::HashMap<String, String>>,
}

impl Config {
    pub fn from_toml(config_path: &Option<camino::Utf8PathBuf>) -> Result<Self> {
        let Some(path) = config_path else {
            return Ok(Self::default());
        };
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading config file '{path}'"))?;
        Self::from_toml_str(&text, path)
    }

    pub fn from_toml_str(text: &str, path: &Utf8Path) -> Result<Self> {
        let root: toml::Value =
            toml::from_str(text).with_context(|| format!("parsing config file '{path}'"))?;
        Ok(Self::from_value(&root))
    }

    pub fn from_value(root: &toml::Value) -> Self {
        root.get("bindings")
            .and_then(|bindings| bindings.get("crystal"))
            .and_then(|crystal| crystal.clone().try_into().ok())
            .unwrap_or_default()
    }

    pub fn renamed(&self, namespace: &str, name: &str) -> Option<&str> {
        self.rename
            .get(namespace)
            .and_then(|table| table.get(name))
            .map(String::as_str)
    }
}
