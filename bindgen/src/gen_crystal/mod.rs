//! Crystal source rendering.

use std::cell::RefCell;
use std::collections::HashSet;

use anyhow::Result;
use camino::Utf8Path;
use uniffi_bindgen::pipeline::initial;

use crate::config::Config;
use crate::pipeline::{self, Root};

pub mod callbacks;
pub mod functions;
pub mod lib_file;
pub mod namespace_file;
pub mod objects;
pub mod records;
pub mod runtime;
pub mod traits;
pub mod types;

pub fn generate(
    initial_root: initial::Root,
    config: &Config,
    out_dir: &Utf8Path,
    crate_filter: Option<&str>,
) -> Result<()> {
    let mut root = pipeline::pipeline().execute(initial_root)?;
    if let Some(filter) = crate_filter {
        pipeline::filter_namespaces(&mut root, filter)?;
    }
    std::fs::create_dir_all(out_dir)?;
    let namespace_configs: Vec<Config> = root
        .namespaces
        .values()
        .map(|ns| config.for_namespace(ns.config_toml.as_deref()))
        .collect::<Result<Vec<_>>>()?;
    let standalone = namespace_configs.iter().all(|config| config.standalone);
    let custom_types = pipeline::types::CustomTypeRegistry::new(
        root.namespaces
            .values()
            .zip(namespace_configs.iter())
            .map(|(ns, config)| (ns.name.clone(), config.custom_types.clone())),
    );
    if standalone {
        runtime::write(out_dir)?;
    }
    for (ns, namespace_config) in root.namespaces.values().zip(namespace_configs.iter()) {
        let ctx = Context {
            root: &root,
            namespace: ns,
            config: namespace_config,
            custom_types: &custom_types,
            standalone,
            emitted_converters: RefCell::new(HashSet::new()),
        };
        lib_file::write(&ctx, out_dir)?;
        namespace_file::write(&ctx, out_dir)?;
    }
    Ok(())
}

pub struct Context<'a> {
    pub root: &'a Root,
    pub namespace: &'a pipeline::Namespace,
    pub config: &'a Config,
    /// Custom-type configuration for every namespace in the root.
    pub custom_types: &'a pipeline::types::CustomTypeRegistry,
    /// Emit `uniffi_runtime.cr` (true) or require the shard (false).
    pub standalone: bool,
    /// Converters already emitted for this namespace, to dedupe compound types.
    pub emitted_converters: RefCell<HashSet<String>>,
}

impl Context<'_> {
    pub fn module_name(&self) -> String {
        if let Some(name) = &self.config.module_name {
            return name.clone();
        }
        let base = pipeline::names::module_name(&self.namespace.name);
        // A generated type may share its name with the namespace module (e.g.
        // `module TraitMethods` + `class TraitMethods`), which is illegal in
        // Crystal. Suffix the module in that case.
        let collides = self.namespace.type_definitions.iter().any(|definition| {
            use pipeline::TypeDefinition;
            let name = match definition {
                TypeDefinition::Record(record) => Some(&record.name),
                TypeDefinition::Enum(enumeration) => Some(&enumeration.name),
                TypeDefinition::Interface(interface) => Some(&interface.name),
                TypeDefinition::CallbackInterface(callback) => Some(&callback.name),
                TypeDefinition::Custom(custom) => Some(&custom.name),
                _ => None,
            };
            name.map(|name| pipeline::names::type_name(name) == base)
                .unwrap_or(false)
        });
        if collides {
            format!("{base}Bindings")
        } else {
            base
        }
    }

    pub fn lib_name(&self) -> String {
        format!("Lib{}", self.module_name())
    }

    pub fn file_stem(&self) -> String {
        pipeline::names::file_stem(&self.namespace.name)
    }

    pub fn link_name(&self) -> String {
        self.config
            .cdylib_name
            .clone()
            .or_else(|| self.root.cdylib.clone())
            .unwrap_or_else(|| self.namespace.name.replace('-', "_"))
    }

    /// True when the namespace exposes `rustbuffer_alloc`, so converters can
    /// serialize straight into Rust memory (one copy instead of two).
    pub fn can_lower_in_place(&self) -> bool {
        self.ffi_function_kind(pipeline::FfiFunctionKind::RustBufferAlloc)
            .is_some()
    }

    pub fn ffi_function_kind(
        &self,
        kind: pipeline::FfiFunctionKind,
    ) -> Option<&pipeline::FfiFunction> {
        self.namespace
            .ffi_definitions
            .iter()
            .find_map(|definition| match definition {
                pipeline::FfiDefinition::RustFunction(function) if function.kind == kind => {
                    Some(function)
                }
                _ => None,
            })
    }

    pub fn ffi_function(&self, name: &str) -> Option<&pipeline::FfiFunction> {
        self.namespace
            .ffi_definitions
            .iter()
            .find_map(|definition| match definition {
                pipeline::FfiDefinition::RustFunction(function) if function.name.0 == name => {
                    Some(function)
                }
                _ => None,
            })
    }

    /// `require` line for the shared runtime.
    pub fn runtime_require(&self) -> &'static str {
        if self.standalone {
            "require \"./uniffi_runtime\""
        } else {
            "require \"uniffi-bindgen-crystal\""
        }
    }

    pub fn type_info(&self, ty: &pipeline::TypeNode) -> pipeline::types::TypeInfo {
        pipeline::types::type_info_resolved(ty, &self.namespace.name, self.custom_types)
    }

    pub fn type_info_shadowed(
        &self,
        ty: &pipeline::TypeNode,
        shadowed: &[String],
    ) -> pipeline::types::TypeInfo {
        pipeline::types::type_info_shadowed(ty, &self.namespace.name, self.custom_types, shadowed)
    }

    /// Custom-type config declared for this namespace.
    pub fn custom_type_config(&self, name: &str) -> Option<&pipeline::types::CustomTypeConfig> {
        self.custom_types.get(&self.namespace.name, name)
    }

    /// `require` lines for the custom types this namespace declares or uses.
    pub fn custom_type_imports(&self) -> Vec<String> {
        let used: Vec<(String, String)> = self
            .namespace
            .type_definitions
            .iter()
            .filter_map(|definition| match definition {
                pipeline::TypeDefinition::Custom(custom) => {
                    Some((self.namespace.name.clone(), custom.name.clone()))
                }
                pipeline::TypeDefinition::External(external) => {
                    Some((external.namespace.clone(), external.name.clone()))
                }
                _ => None,
            })
            .collect();
        self.custom_types.imports_for(&used)
    }

    pub fn converter_emitted(&self, canonical_name: &str) -> bool {
        self.emitted_converters.borrow().contains(canonical_name)
    }

    pub fn mark_converter(&self, canonical_name: &str) {
        self.emitted_converters
            .borrow_mut()
            .insert(canonical_name.to_string());
    }
}
