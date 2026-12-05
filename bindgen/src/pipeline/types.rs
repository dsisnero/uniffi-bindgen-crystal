//! Mapping general-IR types to Crystal type expressions and converters.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::pipeline::{Type, TypeNode};

/// `[bindings.crystal.custom_types.<name>]` from `uniffi.toml`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CustomTypeConfig {
    /// Crystal type users see. Defaults to the builtin type.
    pub type_name: Option<String>,
    /// Builtin -> custom expression; `{}` is replaced with the builtin value.
    pub into_custom: Option<String>,
    /// Custom -> builtin expression; `{}` is replaced with the custom value.
    pub from_custom: Option<String>,
    /// Extra `require` lines needed by the custom type.
    pub imports: Vec<String>,
}

pub type CustomTypes = HashMap<String, CustomTypeConfig>;

/// Custom-type configuration for every namespace in the root, keyed by
/// namespace name.
///
/// A type owned by another namespace must resolve its Crystal name from *that*
/// namespace's `uniffi.toml`, not the current one: an external custom type
/// (`[Custom="other_crate"] typedef string Guid;`) keeps the `Guid` mapping
/// declared by the crate that defines it.
#[derive(Debug, Clone, Default)]
pub struct CustomTypeRegistry {
    namespaces: HashMap<String, CustomTypes>,
}

impl CustomTypeRegistry {
    pub fn new(entries: impl IntoIterator<Item = (String, CustomTypes)>) -> Self {
        Self {
            namespaces: entries.into_iter().collect(),
        }
    }

    pub fn get(&self, namespace: &str, name: &str) -> Option<&CustomTypeConfig> {
        self.namespaces
            .get(namespace)
            .and_then(|custom| custom.get(name))
    }

    /// Imports declared by the custom types this namespace declares or uses.
    pub fn imports_for(&self, used: &[(String, String)]) -> Vec<String> {
        let mut imports = Vec::new();
        for (owner, name) in used {
            if let Some(config) = self.get(owner, name) {
                imports.extend(config.imports.iter().cloned());
            }
        }
        imports.sort();
        imports.dedup();
        imports
    }
}

use super::ffi::ffi_type_name;
use super::names::{module_name, type_name};

/// Everything the renderer needs to know about a type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeInfo {
    /// Crystal type expression, e.g. `Array(String?)`.
    pub ty: String,
    /// Fully qualified converter namespace/module, e.g. `Arithmetic::FfiConverterTypePerson`.
    pub converter: String,
    /// Crystal FFI type, e.g. `UniFFI::RustBuffer`.
    pub ffi: String,
    /// True when values cross the FFI as a `RustBuffer`.
    pub is_buffer: bool,
}

impl TypeInfo {
    pub fn lift(&self, expr: &str) -> String {
        format!("{}.lift({expr})", self.converter)
    }

    pub fn lower(&self, expr: &str) -> String {
        format!("{}.lower({expr})", self.converter)
    }

    pub fn read(&self, io: &str) -> String {
        format!("{}.read({io})", self.converter)
    }

    pub fn write(&self, io: &str, expr: &str) -> String {
        format!("{}.write({io}, {expr})", self.converter)
    }

    pub fn lift_exception(&self, expr: &str) -> String {
        format!("{}.lift_exception({expr})", self.converter)
    }

    /// Byte size of the wire encoding, used to allocate the Rust buffer once.
    pub fn allocation_size(&self, expr: &str) -> String {
        format!("{}.allocation_size({expr})", self.converter)
    }
}

/// Resolve a type node in the context of `current` namespace.
pub fn type_info(ty: &TypeNode, current: &str) -> TypeInfo {
    type_info_resolved(ty, current, &CustomTypeRegistry::default())
}

/// Resolve a type node, honouring per-namespace custom-type configuration.
pub fn type_info_resolved(ty: &TypeNode, current: &str, custom: &CustomTypeRegistry) -> TypeInfo {
    type_info_shadowed(ty, current, custom, &[])
}

/// Resolve a type node inside a lexical scope that shadows some type names.
///
/// Enum variant classes nest inside the enum class, so a variant called
/// `Return` with a field of type `Return` would otherwise resolve to itself.
pub fn type_info_shadowed(
    ty: &TypeNode,
    current: &str,
    custom: &CustomTypeRegistry,
    shadowed: &[String],
) -> TypeInfo {
    TypeInfo {
        ty: crystal_type_shadowed(&ty.ty, current, custom, shadowed),
        converter: converter_name(&ty.canonical_name, owning_namespace(&ty.ty), current),
        ffi: ffi_type_name(&ty.ffi_type, current),
        is_buffer: matches!(ty.ffi_type, crate::pipeline::FfiType::RustBuffer(_)),
    }
}

fn converter_name(canonical_name: &str, owner: Option<&str>, current: &str) -> String {
    let name = format!("FfiConverter{canonical_name}");
    match owner {
        Some(namespace) if namespace != current => format!("{}::{name}", module_name(namespace)),
        _ => name,
    }
}

/// Namespace that defines a named type, if any.
pub fn owning_namespace(ty: &Type) -> Option<&str> {
    match ty {
        Type::Record { namespace, .. }
        | Type::Enum { namespace, .. }
        | Type::Interface { namespace, .. }
        | Type::CallbackInterface { namespace, .. }
        | Type::Custom { namespace, .. } => Some(namespace.as_str()),
        _ => None,
    }
}

/// Crystal type expression for a type.
pub fn crystal_type(ty: &Type, current: &str) -> String {
    crystal_type_with(ty, current, &CustomTypeRegistry::default())
}

fn crystal_type_with(ty: &Type, current: &str, custom: &CustomTypeRegistry) -> String {
    crystal_type_shadowed(ty, current, custom, &[])
}

fn crystal_type_shadowed(
    ty: &Type,
    current: &str,
    custom: &CustomTypeRegistry,
    shadowed: &[String],
) -> String {
    // A variant class named `String`, `Bool`, `Array`, ... shadows the
    // top-level constant inside that class, so qualify it with `::`.
    let scoped = |name: &str| {
        if shadowed.iter().any(|shadow| shadow == name) {
            format!("::{name}")
        } else {
            name.to_string()
        }
    };

    match ty {
        Type::UInt8 => scoped("UInt8"),
        Type::Int8 => scoped("Int8"),
        Type::UInt16 => scoped("UInt16"),
        Type::Int16 => scoped("Int16"),
        Type::UInt32 => scoped("UInt32"),
        Type::Int32 => scoped("Int32"),
        Type::UInt64 => scoped("UInt64"),
        Type::Int64 => scoped("Int64"),
        Type::Float32 => scoped("Float32"),
        Type::Float64 => scoped("Float64"),
        Type::Boolean => scoped("Bool"),
        Type::String => scoped("String"),
        Type::Bytes => scoped("Bytes"),
        Type::Timestamp => scoped("Time"),
        Type::Duration => format!("{}::Span", scoped("Time")),
        Type::Optional { inner_type } => {
            format!(
                "{}?",
                crystal_type_shadowed(inner_type, current, custom, shadowed)
            )
        }
        Type::Sequence { inner_type } => {
            format!(
                "Array({})",
                crystal_type_shadowed(inner_type, current, custom, shadowed)
            )
        }
        Type::Set { inner_type } => {
            format!(
                "Set({})",
                crystal_type_shadowed(inner_type, current, custom, shadowed)
            )
        }
        Type::Map {
            key_type,
            value_type,
        } => format!(
            "Hash({}, {})",
            crystal_type_shadowed(key_type, current, custom, shadowed),
            crystal_type_shadowed(value_type, current, custom, shadowed)
        ),
        Type::Box { inner_type } => crystal_type_shadowed(inner_type, current, custom, shadowed),
        Type::Record {
            namespace, name, ..
        }
        | Type::Enum {
            namespace, name, ..
        }
        | Type::Interface {
            namespace, name, ..
        }
        | Type::CallbackInterface {
            namespace, name, ..
        } => user_type_name_shadowed(namespace, name, current, shadowed),
        Type::Custom {
            namespace,
            name,
            builtin,
            ..
        } => custom
            .get(namespace, name)
            .and_then(|config| config.type_name.clone())
            .unwrap_or_else(|| crystal_type_shadowed(builtin, current, custom, shadowed)),
    }
}

fn user_type_name_shadowed(
    namespace: &str,
    name: &str,
    current: &str,
    shadowed: &[String],
) -> String {
    let bare = type_name(name);
    if shadowed.iter().any(|shadow| shadow == &bare) {
        return format!("{}::{bare}", module_name(namespace));
    }
    user_type_name(namespace, name, current)
}

fn user_type_name(namespace: &str, name: &str, current: &str) -> String {
    let name = type_name(name);
    if namespace == current {
        name
    } else {
        format!("{}::{name}", module_name(namespace))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simple(ty: Type) -> TypeNode {
        TypeNode {
            canonical_name: match &ty {
                Type::UInt64 => "UInt64".into(),
                Type::String => "String".into(),
                _ => "Type".into(),
            },
            id: 0,
            is_used_as_error: false,
            has_from_unexpected_callback_error_impl: false,
            ffi_type: match &ty {
                Type::UInt64 => crate::pipeline::FfiType::UInt64,
                _ => crate::pipeline::FfiType::RustBuffer(None),
            },
            ty,
        }
    }

    #[test]
    fn primitive_names() {
        let info = type_info(&simple(Type::UInt64), "arithmetic");
        assert_eq!(info.ty, "UInt64");
        assert_eq!(info.converter, "FfiConverterUInt64");
        assert!(!info.is_buffer);
    }

    #[test]
    fn string_is_buffered() {
        let info = type_info(&simple(Type::String), "arithmetic");
        assert_eq!(info.ty, "String");
        assert!(info.is_buffer);
        assert_eq!(info.ffi, "UniFFI::RustBuffer");
    }

    #[test]
    fn external_custom_type_uses_defining_namespace_config() {
        let mut owner = CustomTypes::new();
        owner.insert(
            "Guid".to_string(),
            CustomTypeConfig {
                type_name: Some("Guid".to_string()),
                imports: vec!["uri".to_string()],
                ..Default::default()
            },
        );
        let registry = CustomTypeRegistry::new([("owner".to_string(), owner)]);
        let custom = TypeNode {
            canonical_name: "TypeGuid".into(),
            id: 1,
            is_used_as_error: false,
            has_from_unexpected_callback_error_impl: false,
            ffi_type: crate::pipeline::FfiType::RustBuffer(Some("owner".into())),
            ty: Type::Custom {
                namespace: "owner".into(),
                name: "Guid".into(),
                orig_name: "Guid".into(),
                builtin: Box::new(Type::String),
            },
        };

        let info = type_info_resolved(&custom, "consumer", &registry);
        assert_eq!(info.ty, "Guid");
        assert_eq!(info.converter, "Owner::FfiConverterTypeGuid");

        // Without config the builtin type is used (as for local custom types).
        let info = type_info_resolved(&custom, "consumer", &CustomTypeRegistry::default());
        assert_eq!(info.ty, "String");

        assert_eq!(
            registry.imports_for(&[("owner".to_string(), "Guid".to_string())]),
            vec!["uri".to_string()]
        );
    }
}
