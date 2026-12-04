//! Mapping the general IR's `FfiType` into Crystal FFI type expressions.

use crate::pipeline::{FfiType, HandleKind};

use super::names::module_name;

/// Crystal type expression used in `lib` declarations.
pub fn ffi_type_name(ty: &FfiType, namespace: &str) -> String {
    match ty {
        FfiType::UInt8 => "UInt8".into(),
        FfiType::Int8 => "Int8".into(),
        FfiType::UInt16 => "UInt16".into(),
        FfiType::Int16 => "Int16".into(),
        FfiType::UInt32 => "UInt32".into(),
        FfiType::Int32 => "Int32".into(),
        FfiType::UInt64 => "UInt64".into(),
        FfiType::Int64 => "Int64".into(),
        FfiType::Float32 => "Float32".into(),
        FfiType::Float64 => "Float64".into(),
        FfiType::RustBuffer(_) => "UniFFI::RustBuffer".into(),
        FfiType::ForeignBytes => "UniFFI::ForeignBytes".into(),
        FfiType::RustCallStatus => "UniFFI::RustCallStatus".into(),
        FfiType::Handle(_) => "UInt64".into(),
        FfiType::VoidPointer => "Pointer(Void)".into(),
        FfiType::Reference(inner) | FfiType::MutReference(inner) => {
            format!("Pointer({})", ffi_type_name(inner, namespace))
        }
        FfiType::Struct(name) => format!("Lib{}::{}", module_name(namespace), name.0),
        // Foreign-future completers are Rust function pointers that Crystal must
        // only carry around. Keeping them as `Void*` avoids Crystal's Proc
        // packing (a `{fn_ptr, closure}` pair) across fiber/closure boundaries.
        FfiType::Function(name) if name.0.starts_with("ForeignFutureComplete") => "Void*".into(),
        FfiType::Function(name) => format!("Lib{}::{}", module_name(namespace), name.0),
    }
}

/// Returns true when the handle kind carries a callback interface vtable.
pub fn is_callback_handle(ty: &FfiType) -> bool {
    matches!(ty, FfiType::Handle(HandleKind::TraitInterface { .. }))
}
