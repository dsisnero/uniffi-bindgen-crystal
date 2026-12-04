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
    /// Crystal mappings for UniFFI custom types.
    pub custom_types: crate::pipeline::types::CustomTypes,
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

    /// Overlay the crate-level `uniffi.toml` config on top of this one.
    pub fn for_namespace(&self, config_toml: Option<&str>) -> Config {
        let mut merged = self.clone();
        if let Some(text) = config_toml {
            if let Ok(value) = toml::from_str::<toml::Value>(text) {
                merged.overlay(Config::from_value(&value));
            }
        }
        merged
    }

    fn overlay(&mut self, other: Config) {
        if other.module_name.is_some() {
            self.module_name = other.module_name;
        }
        if other.cdylib_name.is_some() {
            self.cdylib_name = other.cdylib_name;
        }
        self.omit_checksums |= other.omit_checksums;
        self.custom_types.extend(other.custom_types);
    }
}
