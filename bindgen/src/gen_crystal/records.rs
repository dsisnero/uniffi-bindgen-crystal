//! Rendering of records and enums, together with their converters.

use std::fmt::Write;

use crate::pipeline::names::{member_name, type_name, variant_name};
use crate::pipeline::{Enum, FieldsKind, Record, TypeNode, UniffiTraitMethods, Variant};

use super::functions::{default_expr, emit_call, is_void};
use super::Context;

pub fn emit_doc(out: &mut String, indent: &str, docstring: &Option<String>) {
    let Some(doc) = docstring else { return };
    for line in doc.lines() {
        writeln!(
            out,
            "{indent}#{}",
            if line.is_empty() {
                String::new()
            } else {
                format!(" {line}")
            }
        )
        .unwrap();
    }
}

/// Error variants inherit `@message`, `@cause` and `@backtrace` from
/// `Exception`, so fields with those names use a distinct instance variable.
fn storage_field_name(is_error: bool, field: &str) -> String {
    if is_error && matches!(field, "message" | "cause" | "backtrace") {
        format!("uniffi_{field}")
    } else {
        field.to_string()
    }
}

fn field_name(index: usize, name: &str, kind: &FieldsKind) -> String {
    match kind {
        FieldsKind::Unnamed => format!("e{index}"),
        FieldsKind::Named | FieldsKind::Unit => member_name(name),
    }
}

pub fn emit_record(out: &mut String, ctx: &Context<'_>, record: &Record) {
    let name = type_name(&record.name);
    let traits = &record.uniffi_trait_methods;
    emit_doc(out, "  ", &record.docstring);
    writeln!(out, "  struct {name}").unwrap();
    if traits.ord_cmp.is_some() {
        writeln!(out, "    include Comparable({name})").unwrap();
    }
    let mutable = ctx
        .config
        .is_mutable_record(&record.name, &record.orig_name);
    for field in &record.fields {
        emit_doc(out, "    ", &field.docstring);
        let info = ctx.type_info(&field.ty);
        let accessor = if mutable { "property" } else { "getter" };
        writeln!(
            out,
            "    {accessor} {} : {}",
            member_name(&field.name),
            info.ty
        )
        .unwrap();
    }
    if !record.fields.is_empty() {
        writeln!(out).unwrap();
        // Crystal requires defaulted parameters last.
        let mut params: Vec<String> = Vec::new();
        let defaults: Vec<Option<String>> = record
            .fields
            .iter()
            .map(|field| {
                let info = ctx.type_info(&field.ty);
                match &field.default {
                    Some(default) => {
                        let arg = crate::pipeline::Argument {
                            name: field.name.clone(),
                            orig_name: field.orig_name.clone(),
                            ty: field.ty.clone(),
                            pass_by: crate::pipeline::PassBy::Value,
                            optional: false,
                            default: Some(default.clone()),
                        };
                        default_expr(&arg, &info.ty)
                    }
                    None => None,
                }
            })
            .collect();
        let trailing = defaults.iter().rev().take_while(|d| d.is_some()).count();
        let total_defaults = defaults.iter().filter(|d| d.is_some()).count();
        let all_defaults_trailing = trailing == total_defaults;
        for (index, field) in record.fields.iter().enumerate() {
            let info = ctx.type_info(&field.ty);
            let mut param = format!("@{} : {}", member_name(&field.name), info.ty);
            let apply_default = if all_defaults_trailing {
                index >= defaults.len() - trailing
            } else {
                true
            };
            if apply_default {
                if let Some(default) = &defaults[index] {
                    param.push_str(" = ");
                    param.push_str(default);
                }
            }
            params.push(param);
        }
        // Crystal requires defaulted positional parameters to be trailing. If a
        // UDL default is followed by a required field, fall back to a
        // named-only initializer, which allows defaults in any position.
        let splat = if all_defaults_trailing { "" } else { "*, " };
        writeln!(out, "    def initialize({splat}{})", params.join(", ")).unwrap();
        writeln!(out, "    end").unwrap();
    }
    emit_value_semantics(
        out,
        &record.fields,
        |field| member_name(&field.name),
        traits.eq_eq.is_none(),
        traits.hash_hash.is_none(),
    );
    emit_value_trait_methods(out, ctx, &record.self_type, &name, traits, "    ");
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();

    emit_record_converter(out, ctx, record);
}

fn emit_value_semantics(
    out: &mut String,
    fields: &[crate::pipeline::Field],
    name_of: impl Fn(&crate::pipeline::Field) -> String,
    emit_eq: bool,
    emit_hash: bool,
) {
    let names: Vec<String> = fields.iter().map(&name_of).collect();
    writeln!(out).unwrap();
    if emit_eq {
        let comparison = if names.is_empty() {
            "true".to_string()
        } else {
            names
                .iter()
                .map(|name| format!("@{} == other.{}", name, name))
                .collect::<Vec<_>>()
                .join(" && ")
        };
        writeln!(out, "    def ==(other : self) : ::Bool").unwrap();
        writeln!(out, "      {comparison}").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }
    if emit_hash {
        writeln!(out, "    def hash(hasher)").unwrap();
        for name in &names {
            writeln!(out, "      hasher = @{name}.hash(hasher)").unwrap();
        }
        writeln!(out, "      hasher").unwrap();
        writeln!(out, "    end").unwrap();
    }
}

/// `Debug`/`Display`/`Eq`/`Ord`/`Hash` exported from Rust for a record or enum.
///
/// These must call into Rust: upstream deliberately implements non-obvious
/// equality/ordering (for example comparing only one field), so deriving them
/// from Crystal fields would be wrong.
fn emit_value_trait_methods(
    out: &mut String,
    ctx: &Context<'_>,
    self_ty: &TypeNode,
    base_name: &str,
    traits: &UniffiTraitMethods,
    indent: &str,
) {
    let converter = ctx.type_info(self_ty).converter;
    let receiver = format!("{converter}.lower(self)");

    if let Some(method) = &traits.display_fmt {
        writeln!(out, "{indent}# `Display` trait implementation.").unwrap();
        writeln!(out, "{indent}def to_s(io : IO) : Nil").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some(&receiver),
            &format!("{indent}  "),
        );
        writeln!(out, "{indent}  io << FfiConverterString.lift(result)").unwrap();
        writeln!(out, "{indent}end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &traits.debug_fmt {
        writeln!(out, "{indent}# `Debug` trait implementation.").unwrap();
        writeln!(out, "{indent}def inspect(io : IO) : Nil").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some(&receiver),
            &format!("{indent}  "),
        );
        writeln!(out, "{indent}  io << FfiConverterString.lift(result)").unwrap();
        writeln!(out, "{indent}end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &traits.eq_eq {
        writeln!(out, "{indent}# `Eq` trait implementation.").unwrap();
        writeln!(out, "{indent}def ==(other : {base_name}) : ::Bool").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some(&receiver),
            &format!("{indent}  "),
        );
        writeln!(out, "{indent}  FfiConverterBoolean.lift(result)").unwrap();
        writeln!(out, "{indent}end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &traits.hash_hash {
        writeln!(out, "{indent}# `Hash` trait implementation.").unwrap();
        writeln!(out, "{indent}def hash(hasher)").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some(&receiver),
            &format!("{indent}  "),
        );
        writeln!(
            out,
            "{indent}  FfiConverterUInt64.lift(result).hash(hasher)"
        )
        .unwrap();
        writeln!(out, "{indent}end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &traits.ord_cmp {
        let ordering = method
            .callable
            .return_type
            .ty
            .as_ref()
            .map(|ty| ctx.type_info(ty).lift("result"))
            .unwrap_or_else(|| "result".to_string());
        writeln!(out, "{indent}# `Ord` trait implementation.").unwrap();
        writeln!(out, "{indent}def <=>(other : {base_name}) : Int32").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some(&receiver),
            &format!("{indent}  "),
        );
        writeln!(out, "{indent}  {ordering}.to_i32").unwrap();
        writeln!(out, "{indent}end").unwrap();
        writeln!(out).unwrap();
    }
}

fn emit_buffer_lower(out: &mut String, ctx: &Context<'_>, name: &str) {
    if ctx.can_lower_in_place() {
        writeln!(
            out,
            "    def lower(value : {name}) : UniFFI::RustBuffer\n      Ffi.lower_sized(allocation_size(value)) {{ |io| write(io, value) }}\n    end"
        )
        .unwrap();
    } else {
        writeln!(
            out,
            "    def lower(value : {name}) : UniFFI::RustBuffer\n      Ffi.lower {{ |io| write(io, value) }}\n    end"
        )
        .unwrap();
    }
}

fn emit_record_converter(out: &mut String, ctx: &Context<'_>, record: &Record) {
    let canonical = &record.self_type.canonical_name;
    if ctx.converter_emitted(canonical) {
        return;
    }
    let name = type_name(&record.name);
    let info = ctx.type_info(&record.self_type);
    writeln!(out, "  module FfiConverter{canonical}").unwrap();
    writeln!(out, "    extend self").unwrap();
    writeln!(
        out,
        "    def lift(buf : UniFFI::RustBuffer) : {name}\n      Ffi.lift(buf) {{ |io| read(io) }}\n    end"
    )
    .unwrap();
    emit_buffer_lower(out, ctx, &name);
    // Sizing lets `lower` write straight into Rust memory (see `Ffi.lower_sized`).
    writeln!(out, "    def allocation_size(value : {name}) : Int32").unwrap();
    if record.fields.is_empty() {
        writeln!(out, "      0").unwrap();
    } else {
        writeln!(out, "      size = 0").unwrap();
        for field in &record.fields {
            let field_info = ctx.type_info(&field.ty);
            writeln!(
                out,
                "      size += {}",
                field_info.allocation_size(&format!("value.{}", member_name(&field.name)))
            )
            .unwrap();
        }
        writeln!(out, "      size").unwrap();
    }
    writeln!(out, "    end").unwrap();
    writeln!(out, "    def read(io : IO) : {name}").unwrap();
    for field in &record.fields {
        let field_info = ctx.type_info(&field.ty);
        writeln!(
            out,
            "      {} = {}",
            member_name(&field.name),
            field_info.read("io")
        )
        .unwrap();
    }
    let init = record
        .fields
        .iter()
        .map(|field| format!("{}: {}", member_name(&field.name), member_name(&field.name)))
        .collect::<Vec<_>>()
        .join(", ");
    writeln!(out, "      {name}.new({init})").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out, "    def write(io : IO, value : {name}) : Nil").unwrap();
    for field in &record.fields {
        let field_info = ctx.type_info(&field.ty);
        writeln!(
            out,
            "      {}",
            field_info.write("io", &format!("value.{}", member_name(&field.name)))
        )
        .unwrap();
    }
    writeln!(out, "    end").unwrap();
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
    let _ = info;
    ctx.mark_converter(canonical);
}

pub fn emit_enum(out: &mut String, ctx: &Context<'_>, enumeration: &Enum) {
    let is_error = enumeration.self_type.is_used_as_error;
    // "Flat" errors serialize their `Display` message instead of variant data.
    let flat_error = matches!(
        enumeration.shape,
        crate::pipeline::EnumShape::Error { flat: true }
    );
    let name = type_name(&enumeration.name);
    emit_doc(out, "  ", &enumeration.docstring);
    if enumeration.is_flat && !is_error {
        emit_flat_enum(out, ctx, enumeration, &name);
    } else {
        emit_union_enum(out, ctx, enumeration, &name, is_error, flat_error);
    }
    emit_enum_converter(out, ctx, enumeration, &name, is_error, flat_error);
}

fn emit_flat_enum(out: &mut String, ctx: &Context<'_>, enumeration: &Enum, name: &str) {
    let traits = &enumeration.uniffi_trait_methods;
    writeln!(out, "  enum {name} : Int32").unwrap();
    if traits.ord_cmp.is_some() {
        writeln!(out, "    include Comparable({name})").unwrap();
    }
    for (index, variant) in enumeration.variants.iter().enumerate() {
        emit_doc(out, "    ", &variant.docstring);
        writeln!(out, "    {} = {}", variant_name(&variant.name), index + 1).unwrap();
    }
    emit_value_trait_methods(out, ctx, &enumeration.self_type, name, traits, "    ");
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

fn emit_union_enum(
    out: &mut String,
    ctx: &Context<'_>,
    enumeration: &Enum,
    name: &str,
    is_error: bool,
    flat_error: bool,
) {
    let traits = &enumeration.uniffi_trait_methods;
    let base = if is_error { "Exception" } else { "" };
    if base.is_empty() {
        writeln!(out, "  abstract class {name}").unwrap();
    } else {
        writeln!(out, "  abstract class {name} < {base}").unwrap();
    }
    if traits.ord_cmp.is_some() {
        writeln!(out, "    include Comparable({name})").unwrap();
    }
    for (index, variant) in enumeration.variants.iter().enumerate() {
        emit_variant(
            out,
            ctx,
            name,
            variant,
            index,
            VariantFlags {
                is_error,
                flat_error,
                emit_field_eq: traits.eq_eq.is_none(),
                emit_field_hash: traits.hash_hash.is_none(),
            },
        );
    }
    emit_value_trait_methods(out, ctx, &enumeration.self_type, name, traits, "    ");
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

struct VariantFlags {
    is_error: bool,
    flat_error: bool,
    emit_field_eq: bool,
    emit_field_hash: bool,
}

fn emit_variant(
    out: &mut String,
    ctx: &Context<'_>,
    parent: &str,
    variant: &Variant,
    _index: usize,
    flags: VariantFlags,
) {
    let VariantFlags {
        is_error,
        flat_error,
        emit_field_eq,
        emit_field_hash,
    } = flags;
    let variant_name = variant_name(&variant.name);
    emit_doc(out, "    ", &variant.docstring);
    writeln!(out, "    class {variant_name} < {parent}").unwrap();
    // Variant classes nest inside the enum class, so a variant named like
    // another generated type shadows it (e.g. `For::Return` with a `Return`
    // field). Qualify those field types with the namespace module.
    let shadowed = vec![parent.to_string(), variant_name.clone()];
    let fields: Vec<(String, String)> = if flat_error {
        Vec::new()
    } else {
        variant
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                let name = field_name(index, &field.name, &variant.fields_kind);
                let storage = if matches!(variant.fields_kind, FieldsKind::Named) {
                    storage_field_name(is_error, &name)
                } else {
                    name
                };
                let ty = crate::pipeline::types::type_info_shadowed(
                    &field.ty,
                    &ctx.namespace.name,
                    &ctx.config.custom_types,
                    &shadowed,
                )
                .ty;
                (storage, ty)
            })
            .collect()
    };
    for (field, ty) in &fields {
        writeln!(out, "      getter {field} : {ty}").unwrap();
    }
    if flat_error {
        writeln!(out).unwrap();
        writeln!(
            out,
            "      def initialize(message : String = {variant_name:?})"
        )
        .unwrap();
        writeln!(out, "        super(message)").unwrap();
    } else if !fields.is_empty() {
        writeln!(out).unwrap();
        let defaults: Vec<Option<String>> = variant
            .fields
            .iter()
            .enumerate()
            .map(|(index, field)| {
                let storage = field_name(index, &field.name, &variant.fields_kind);
                let info = ctx.type_info_shadowed(&field.ty, &shadowed);
                field.default.as_ref().and_then(|default| {
                    let arg = crate::pipeline::Argument {
                        name: storage.clone(),
                        orig_name: field.orig_name.clone(),
                        ty: field.ty.clone(),
                        pass_by: crate::pipeline::PassBy::Value,
                        optional: false,
                        default: Some(default.clone()),
                    };
                    crate::gen_crystal::functions::default_expr(&arg, &info.ty)
                })
            })
            .collect();
        let trailing = defaults.iter().rev().take_while(|d| d.is_some()).count();
        let all_trailing = trailing == defaults.iter().filter(|d| d.is_some()).count();
        let mut params = Vec::new();
        for (index, ((field, ty), default)) in fields.iter().zip(defaults.iter()).enumerate() {
            let mut param = format!("@{field} : {ty}");
            let apply = if all_trailing {
                index >= defaults.len() - trailing
            } else {
                true
            };
            if apply {
                if let Some(default) = default {
                    param.push_str(" = ");
                    param.push_str(default);
                }
            }
            params.push(param);
        }
        let splat = if all_trailing { "" } else { "*, " };
        writeln!(out, "      def initialize({splat}{})", params.join(", ")).unwrap();
    } else {
        writeln!(out).unwrap();
        writeln!(out, "      def initialize").unwrap();
    }
    if is_error && !flat_error {
        let message = if fields.is_empty() {
            variant_name
        } else {
            let parts = fields
                .iter()
                .zip(variant.fields.iter())
                .map(|((storage, _), field)| format!("{} = #{{{storage}}}", field.name))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{variant_name}: {parts}")
        };
        writeln!(out, "        super({message:?})").unwrap();
    }
    writeln!(out, "      end").unwrap();

    if is_error && matches!(variant.fields_kind, FieldsKind::Named) {
        for field in &variant.fields {
            let name = member_name(&field.name);
            if matches!(name.as_str(), "message" | "cause" | "backtrace") {
                let storage = storage_field_name(true, &name);
                let ty = ctx.type_info(&field.ty).ty;
                writeln!(out).unwrap();
                writeln!(out, "      def {name} : {ty}?").unwrap();
                writeln!(out, "        @{storage}").unwrap();
                writeln!(out, "      end").unwrap();
            }
        }
    }

    if flat_error {
        if emit_field_eq {
            writeln!(out).unwrap();
            writeln!(out, "      def ==(other : self) : ::Bool").unwrap();
            writeln!(out, "        message == other.message").unwrap();
            writeln!(out, "      end").unwrap();
        }
        if emit_field_hash {
            writeln!(out).unwrap();
            writeln!(out, "      def hash(hasher)").unwrap();
            writeln!(out, "        message.hash(hasher)").unwrap();
            writeln!(out, "      end").unwrap();
        }
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
        return;
    }

    let field_names: Vec<String> = fields.iter().map(|(field, _)| field.clone()).collect();
    let comparison = if field_names.is_empty() {
        "true".to_string()
    } else {
        field_names
            .iter()
            .map(|field| format!("@{0} == other.{0}", field))
            .collect::<Vec<_>>()
            .join(" && ")
    };
    if emit_field_eq {
        writeln!(out).unwrap();
        writeln!(out, "      def ==(other : self) : ::Bool").unwrap();
        writeln!(out, "        {comparison}").unwrap();
        writeln!(out, "      end").unwrap();
    }
    if emit_field_hash {
        writeln!(out).unwrap();
        writeln!(out, "      def hash(hasher)").unwrap();
        for field in &field_names {
            writeln!(out, "        hasher = @{field}.hash(hasher)").unwrap();
        }
        writeln!(out, "        hasher").unwrap();
        writeln!(out, "      end").unwrap();
    }
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
}

fn emit_enum_converter(
    out: &mut String,
    ctx: &Context<'_>,
    enumeration: &Enum,
    name: &str,
    is_error: bool,
    flat_error: bool,
) {
    let canonical = &enumeration.self_type.canonical_name;
    if ctx.converter_emitted(canonical) {
        return;
    }
    writeln!(out, "  module FfiConverter{canonical}").unwrap();
    writeln!(out, "    extend self").unwrap();
    writeln!(
        out,
        "    def lift(buf : UniFFI::RustBuffer) : {name}\n      Ffi.lift(buf) {{ |io| read(io) }}\n    end"
    )
    .unwrap();
    emit_buffer_lower(out, ctx, name);
    let flat = flat_error || (enumeration.is_flat && !is_error);
    if flat {
        writeln!(
            out,
            "    def allocation_size(value : {name}) : Int32\n      4\n    end"
        )
        .unwrap();
    } else {
        writeln!(out, "    def allocation_size(value : {name}) : Int32").unwrap();
        writeln!(out, "      size = 4").unwrap();
        writeln!(out, "      case value").unwrap();
        for variant in enumeration.variants.iter() {
            let vname = variant_name(&variant.name);
            writeln!(out, "      when {name}::{vname}").unwrap();
            for (i, field) in variant.fields.iter().enumerate() {
                let info = ctx.type_info(&field.ty);
                let storage_name = field_name(i, &field.name, &variant.fields_kind);
                let storage = if matches!(variant.fields_kind, FieldsKind::Named) {
                    storage_field_name(is_error, &storage_name)
                } else {
                    storage_name
                };
                writeln!(
                    out,
                    "        size += {}",
                    info.allocation_size(&format!("value.{storage}"))
                )
                .unwrap();
            }
        }
        writeln!(out, "      else").unwrap();
        writeln!(
            out,
            "        raise UniFFI::InternalError.new(\"unexpected {name} variant\")"
        )
        .unwrap();
        writeln!(out, "      end").unwrap();
        writeln!(out, "      size").unwrap();
        writeln!(out, "    end").unwrap();
    }
    if is_error {
        writeln!(
            out,
            "    def lift_exception(buf : UniFFI::RustBuffer) : Exception\n      lift(buf)\n    end"
        )
        .unwrap();
    }
    writeln!(out, "    def read(io : IO) : {name}").unwrap();
    writeln!(
        out,
        "      discriminant = io.read_bytes(Int32, IO::ByteFormat::BigEndian)"
    )
    .unwrap();
    if flat_error {
        writeln!(
            out,
            "      message = FfiConverterString.read(io)\n      case discriminant"
        )
        .unwrap();
        for (index, variant) in enumeration.variants.iter().enumerate() {
            writeln!(
                out,
                "      when {} then {name}::{}.new(message)",
                index + 1,
                variant_name(&variant.name)
            )
            .unwrap();
        }
        writeln!(
            out,
            "      else raise UniFFI::InternalError.new(\"invalid {name} discriminant: #{{discriminant}}\")"
        )
        .unwrap();
        writeln!(out, "      end").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out, "    def write(io : IO, value : {name}) : Nil").unwrap();
        writeln!(out, "      case value").unwrap();
        for (index, variant) in enumeration.variants.iter().enumerate() {
            writeln!(out, "      when {name}::{}", variant_name(&variant.name)).unwrap();
            writeln!(
                out,
                "        io.write_bytes({}_i32, IO::ByteFormat::BigEndian)",
                index + 1
            )
            .unwrap();
        }
        writeln!(
            out,
            "      else raise UniFFI::InternalError.new(\"unexpected {name} variant\")"
        )
        .unwrap();
        writeln!(out, "      end").unwrap();
        // Rust reads only the discriminant for flat errors (they are
        // lower-only); writing the message would leave junk in the buffer.
        writeln!(out, "    end").unwrap();
        writeln!(out, "  end").unwrap();
        writeln!(out).unwrap();
        ctx.mark_converter(canonical);
        return;
    }

    if enumeration.is_flat && !is_error {
        writeln!(
            out,
            "      {name}.from_value?(discriminant) || raise UniFFI::InternalError.new(\"invalid {name} discriminant: #{{discriminant}}\")"
        )
        .unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(
            out,
            "    def write(io : IO, value : {name}) : Nil\n      io.write_bytes(value.value, IO::ByteFormat::BigEndian)\n    end"
        )
        .unwrap();
        writeln!(out, "  end").unwrap();
        writeln!(out).unwrap();
        ctx.mark_converter(canonical);
        return;
    }
    writeln!(out, "      case discriminant").unwrap();
    for (index, variant) in enumeration.variants.iter().enumerate() {
        let vname = variant_name(&variant.name);
        let fields = variant
            .fields
            .iter()
            .enumerate()
            .map(|(i, field)| {
                let info = ctx.type_info(&field.ty);
                let _ = field_name(i, &field.name, &variant.fields_kind);
                info.read("io")
            })
            .collect::<Vec<_>>();
        if fields.is_empty() {
            writeln!(out, "      when {} then {name}::{vname}.new", index + 1).unwrap();
        } else {
            let arguments = variant
                .fields
                .iter()
                .enumerate()
                .zip(fields.iter())
                .map(|((field_index, field), value)| {
                    let name = field_name(field_index, &field.name, &variant.fields_kind);
                    let storage = if matches!(variant.fields_kind, FieldsKind::Named) {
                        storage_field_name(is_error, &name)
                    } else {
                        name
                    };
                    format!("{storage}: {value}")
                })
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(
                out,
                "      when {} then {name}::{vname}.new({arguments})",
                index + 1
            )
            .unwrap();
        }
    }
    writeln!(
        out,
        "      else raise UniFFI::InternalError.new(\"invalid {name} discriminant: #{{discriminant}}\")"
    )
    .unwrap();
    writeln!(out, "      end").unwrap();
    writeln!(out, "    end").unwrap();

    writeln!(out, "    def write(io : IO, value : {name}) : Nil").unwrap();
    writeln!(out, "      case value").unwrap();
    for (index, variant) in enumeration.variants.iter().enumerate() {
        let vname = variant_name(&variant.name);
        writeln!(out, "      when {name}::{vname}").unwrap();
        writeln!(
            out,
            "        io.write_bytes({}_i32, IO::ByteFormat::BigEndian)",
            index + 1
        )
        .unwrap();
        for (i, field) in variant.fields.iter().enumerate() {
            let info = ctx.type_info(&field.ty);
            let name = field_name(i, &field.name, &variant.fields_kind);
            let storage = if matches!(variant.fields_kind, FieldsKind::Named) {
                storage_field_name(is_error, &name)
            } else {
                name
            };
            let access = format!("value.{storage}");
            writeln!(out, "        {}", info.write("io", &access)).unwrap();
        }
    }
    writeln!(
        out,
        "      else raise UniFFI::InternalError.new(\"unexpected {name} variant\")"
    )
    .unwrap();
    writeln!(out, "      end").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
    ctx.mark_converter(canonical);
}

pub fn unused_is_void_marker(ty: &Option<crate::pipeline::TypeNode>) -> bool {
    is_void(ty)
}
