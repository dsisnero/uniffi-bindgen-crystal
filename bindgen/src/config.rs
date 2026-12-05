//! `[bindings.crystal]` section of `uniffi.toml`.

use anyhow::{Context, Result};
use camino::Utf8Path;
use serde::{Deserialize, Serialize};

/// Crystal bindings configuration.
fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Crystal module name for a namespace. Defaults to the UpperCamelCase
    /// namespace name.
    pub module_name: Option<String>,
    /// Overrides the library passed to `@[Link(...)]`.
    pub cdylib_name: Option<String>,
    /// Skip emitting contract-version and checksum verification.
    pub omit_checksums: bool,
    /// Emit `uniffi_runtime.cr` next to the bindings (default). Set to false to
    /// `require "uniffi-bindgen-crystal"` from the shard instead.
    #[serde(default = "default_true")]
    pub standalone: bool,
    /// Crystal mappings for UniFFI custom types.
    pub custom_types: crate::pipeline::types::CustomTypes,
    /// Record names (Rust or renamed) whose fields should get setters.
    /// Crystal records are immutable by default (`getter`), matching upstream.
    pub mutable_records: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            module_name: None,
            cdylib_name: None,
            omit_checksums: false,
            standalone: true,
            custom_types: Default::default(),
            mutable_records: Vec::new(),
        }
    }
}

impl Config {
    pub fn is_mutable_record(&self, name: &str, orig_name: &str) -> bool {
        self.mutable_records
            .iter()
            .any(|candidate| candidate == name || candidate == orig_name)
    }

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
        Self::from_value(&root).with_context(|| format!("reading [bindings.crystal] from '{path}'"))
    }

    /// Extract `[bindings.crystal]`, defaulting when the section is absent.
    ///
    /// Unknown keys are an error: silently falling back to defaults would drop
    /// settings that the user did write (for example an option this generator
    /// does not support).
    pub fn from_value(root: &toml::Value) -> Result<Self> {
        let Some(crystal) = root
            .get("bindings")
            .and_then(|bindings| bindings.get("crystal"))
        else {
            return Ok(Self::default());
        };
        crystal
            .clone()
            .try_into()
            .context("invalid [bindings.crystal] section")
    }

    /// Overlay the crate-level `uniffi.toml` config on top of this one.
    pub fn for_namespace(&self, config_toml: Option<&str>) -> Result<Config> {
        let mut merged = self.clone();
        if let Some(text) = config_toml {
            let value: toml::Value =
                toml::from_str(text).context("parsing the crate's uniffi.toml")?;
            merged.overlay(Config::from_value(&value)?);
        }
        Ok(merged)
    }

    fn overlay(&mut self, other: Config) {
        if other.module_name.is_some() {
            self.module_name = other.module_name;
        }
        if other.cdylib_name.is_some() {
            self.cdylib_name = other.cdylib_name;
        }
        self.omit_checksums |= other.omit_checksums;
        self.standalone &= other.standalone;
        self.custom_types.extend(other.custom_types);
        self.mutable_records.extend(other.mutable_records);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Config {
        let value: toml::Value = toml::from_str(text).unwrap();
        Config::from_value(&value).unwrap()
    }

    #[test]
    fn standalone_defaults_to_true() {
        assert!(Config::default().standalone);
        assert!(parse("").standalone);
        assert!(parse("[bindings.crystal]\nmodule_name = \"X\"").standalone);
    }

    #[test]
    fn parses_standalone_false() {
        assert!(!parse("[bindings.crystal]\nstandalone = false").standalone);
    }

    #[test]
    fn crate_config_overlays_cli_config() {
        let base = parse("[bindings.crystal]\nstandalone = false\nmodule_name = \"Base\"");
        let merged = base
            .for_namespace(Some(
                "[bindings.crystal]\nmodule_name = \"Crate\"\ncustom_types.Foo.type_name = \"Foo\"",
            ))
            .unwrap();
        assert!(!merged.standalone, "explicit false must not be overwritten");
        assert_eq!(merged.module_name.as_deref(), Some("Crate"));
        assert!(merged.custom_types.contains_key("Foo"));
    }

    #[test]
    fn crate_config_overlay_merges_scalars_and_lists() {
        let base = parse(
            "[bindings.crystal]\nmodule_name = \"Base\"\ncdylib_name = \"base_lib\"\n\
             mutable_records = [\"FromCli\"]",
        );
        let merged = base
            .for_namespace(Some(
                "[bindings.crystal]\ncdylib_name = \"crate_lib\"\nomit_checksums = true\n\
                 mutable_records = [\"FromCrate\"]",
            ))
            .unwrap();
        // Unset crate-level keys keep the CLI value.
        assert_eq!(merged.module_name.as_deref(), Some("Base"));
        // Set crate-level keys win.
        assert_eq!(merged.cdylib_name.as_deref(), Some("crate_lib"));
        assert!(merged.omit_checksums);
        assert!(merged.standalone, "standalone stays true unless disabled");
        // Lists are additive so both sources match.
        assert!(merged.is_mutable_record("FromCli", "FromCli"));
        assert!(merged.is_mutable_record("FromCrate", "FromCrate"));
    }

    #[test]
    fn for_namespace_without_crate_config_keeps_cli_config() {
        let base = parse("[bindings.crystal]\nmodule_name = \"Base\"");
        assert_eq!(
            base.for_namespace(None).unwrap().module_name.as_deref(),
            Some("Base")
        );
    }

    #[test]
    fn invalid_crate_config_is_an_error() {
        let base = parse("[bindings.crystal]\nmodule_name = \"Base\"");
        let error = base
            .for_namespace(Some("not = valid = toml"))
            .expect_err("malformed crate config must not be ignored");
        assert!(error.to_string().contains("uniffi.toml"), "{error}");
    }

    #[test]
    fn unknown_keys_are_rejected() {
        let value: toml::Value =
            toml::from_str("[bindings.crystal]\nmodule_name = \"X\"\nbogus_key = 1").unwrap();
        let error = Config::from_value(&value).expect_err("unknown keys must not be ignored");
        assert!(error.to_string().contains("bindings.crystal"), "{error}");
    }

    #[test]
    fn mutable_records_match_name_and_orig_name() {
        let config = parse("[bindings.crystal]\nmutable_records = [\"Renamed\", \"Original\"]");
        assert!(config.is_mutable_record("Renamed", "Ignored"));
        assert!(config.is_mutable_record("Other", "Original"));
        assert!(!config.is_mutable_record("Other", "Ignored"));
    }

    #[test]
    fn parses_link_and_checksum_overrides() {
        let config = parse(
            "[bindings.crystal]\ncdylib_name = \"my_cdylib\"\nomit_checksums = true\n\
             module_name = \"CustomModule\"",
        );
        assert_eq!(config.cdylib_name.as_deref(), Some("my_cdylib"));
        assert!(config.omit_checksums);
        assert_eq!(config.module_name.as_deref(), Some("CustomModule"));
    }
}
