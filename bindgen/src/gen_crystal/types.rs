//! Rendering of Crystal `FfiConverter` modules.

use std::fmt::Write;

use crate::pipeline::names::member_name;
use crate::pipeline::{Type, TypeDefinition, TypeNode};

use super::Context;

/// Emit the converter for a type definition, if this generator owns it.
pub fn emit_converter(out: &mut String, ctx: &Context<'_>, definition: &TypeDefinition) {
    match definition {
        TypeDefinition::Simple(ty) => emit_builtin(out, ctx, ty),
        TypeDefinition::Box(boxed) => emit_boxed(out, ctx, &boxed.self_type, &boxed.inner),
        TypeDefinition::Optional(optional) => {
            emit_optional(out, ctx, &optional.self_type, &optional.inner)
        }
        TypeDefinition::Sequence(sequence) => {
            emit_sequence(out, ctx, &sequence.self_type, &sequence.inner)
        }
        TypeDefinition::Set(set) => emit_set(out, ctx, &set.self_type, &set.inner),
        TypeDefinition::Map(map) => emit_map(out, ctx, &map.self_type, &map.key, &map.value),
        // Emitted next to the type declaration by `records`.
        TypeDefinition::Record(_)
        | TypeDefinition::Enum(_)
        | TypeDefinition::Interface(_)
        | TypeDefinition::CallbackInterface(_) => {}
        TypeDefinition::Custom(custom) => emit_custom(out, ctx, custom),
        // Defined by another namespace's generated file.
        TypeDefinition::External(_) => {}
    }
}

fn start(out: &mut String, ctx: &Context<'_>, ty: &TypeNode) -> bool {
    if ctx.converter_emitted(&ty.canonical_name) {
        return false;
    }
    writeln!(out, "  module FfiConverter{}", ty.canonical_name).unwrap();
    writeln!(out, "    extend self").unwrap();
    true
}

fn finish(out: &mut String, ctx: &Context<'_>, ty: &TypeNode) {
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
    ctx.mark_converter(&ty.canonical_name);
}

/// `lift`/`lower` for a value that crosses the FFI as a `RustBuffer`.
fn buffer_lift_lower(out: &mut String, ctx: &Context<'_>, self_ty: &TypeNode) {
    let info = ctx.type_info(self_ty);
    writeln!(
        out,
        "    def lift(buf : UniFFI::RustBuffer) : {}\n      Ffi.lift(buf) {{ |io| read(io) }}\n    end",
        info.ty
    )
    .unwrap();
    if ctx.can_lower_in_place() {
        writeln!(
            out,
            "    def lower(value : {}) : UniFFI::RustBuffer\n      Ffi.lower_sized(allocation_size(value)) {{ |io| write(io, value) }}\n    end",
            info.ty
        )
        .unwrap();
    } else {
        writeln!(
            out,
            "    def lower(value : {}) : UniFFI::RustBuffer\n      Ffi.lower {{ |io| write(io, value) }}\n    end",
            info.ty
        )
        .unwrap();
    }
}

/// Fixed wire size for primitives, timestamps and durations.
fn fixed_size(ty: &Type) -> Option<usize> {
    match ty {
        Type::Boolean | Type::UInt8 | Type::Int8 => Some(1),
        Type::UInt16 | Type::Int16 => Some(2),
        Type::UInt32 | Type::Int32 | Type::Float32 => Some(4),
        Type::UInt64 | Type::Int64 | Type::Float64 => Some(8),
        Type::Timestamp | Type::Duration => Some(12),
        _ => None,
    }
}

fn emit_allocation_size(out: &mut String, signature: &str, body: &str) {
    writeln!(out, "    def allocation_size({signature}) : Int32").unwrap();
    for line in body.lines() {
        writeln!(out, "      {line}").unwrap();
    }
    writeln!(out, "    end").unwrap();
}

fn emit_builtin(out: &mut String, ctx: &Context<'_>, ty: &TypeNode) {
    if !start(out, ctx, ty) {
        return;
    }
    let info = ctx.type_info(ty);
    match &ty.ty {
        Type::Boolean => {
            writeln!(
                out,
                "    def lift(value : Int8) : Bool\n      value != 0\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def lower(value : Bool) : Int8\n      value ? 1_i8 : 0_i8\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def read(io : IO) : Bool\n      io.read_byte.not_nil! != 0\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def write(io : IO, value : Bool) : Nil\n      io.write_byte(value ? 1_u8 : 0_u8)\n    end"
            )
            .unwrap();
        }
        Type::String => {
            writeln!(
                out,
                "    def lift(buf : UniFFI::RustBuffer) : String\n      begin\n        String.new(buf.data, buf.size)\n      ensure\n        Ffi.rustbuffer_free(buf)\n      end\n    end"
            )
            .unwrap();
            // Top-level strings travel as raw UTF-8 bytes and `from_bytes`
            // already copies once, so in-place lowering cannot remove a copy.
            writeln!(
                out,
                "    def lower(value : String) : UniFFI::RustBuffer\n      Ffi.rustbuffer_from_bytes(value.to_slice)\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def read(io : IO) : String\n      length = io.read_bytes(Int32, IO::ByteFormat::BigEndian)\n      io.read_string(length)\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def write(io : IO, value : String) : Nil\n      bytes = value.to_slice\n      io.write_bytes(bytes.size, IO::ByteFormat::BigEndian)\n      io.write(bytes)\n    end"
            )
            .unwrap();
        }
        Type::Bytes => {
            buffer_lift_lower(out, ctx, ty);
            writeln!(
                out,
                "    def read(io : IO) : Bytes\n      length = io.read_bytes(Int32, IO::ByteFormat::BigEndian)\n      bytes = Bytes.new(length)\n      io.read_fully(bytes)\n      bytes\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def write(io : IO, value : Bytes) : Nil\n      io.write_bytes(value.size, IO::ByteFormat::BigEndian)\n      io.write(value)\n    end"
            )
            .unwrap();
        }
        Type::Timestamp => {
            buffer_lift_lower(out, ctx, ty);
            writeln!(
                out,
                "    # Rust encodes pre-epoch timestamps as a negative whole-second part\n    # plus a positive fractional part (`UNIX_EPOCH - Duration`).\n    def read(io : IO) : Time\n      seconds = io.read_bytes(Int64, IO::ByteFormat::BigEndian)\n      nanos = io.read_bytes(UInt32, IO::ByteFormat::BigEndian)\n      base = Time.unix(seconds)\n      seconds >= 0 ? base + nanos.nanoseconds : base - nanos.nanoseconds\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def write(io : IO, value : Time) : Nil\n      seconds = value.to_unix\n      nanos = value.nanosecond\n      if seconds >= 0\n        io.write_bytes(seconds, IO::ByteFormat::BigEndian)\n        io.write_bytes(nanos.to_u32, IO::ByteFormat::BigEndian)\n      elsif nanos == 0\n        io.write_bytes(seconds, IO::ByteFormat::BigEndian)\n        io.write_bytes(0_u32, IO::ByteFormat::BigEndian)\n      else\n        # -1.25s -> seconds=-1, nanos=250_000_000 (not floor/1000000000-...)\n        io.write_bytes(seconds + 1, IO::ByteFormat::BigEndian)\n        io.write_bytes((1_000_000_000 - nanos).to_u32, IO::ByteFormat::BigEndian)\n      end\n    end"
            )
            .unwrap();
        }
        Type::Duration => {
            buffer_lift_lower(out, ctx, ty);
            writeln!(
                out,
                "    def read(io : IO) : Time::Span\n      seconds = io.read_bytes(UInt64, IO::ByteFormat::BigEndian)\n      nanos = io.read_bytes(UInt32, IO::ByteFormat::BigEndian)\n      Time::Span.new(seconds: seconds.to_i64, nanoseconds: nanos.to_i64)\n    end"
            )
            .unwrap();
            writeln!(
                out,
                "    def write(io : IO, value : Time::Span) : Nil\n      total = value.total_nanoseconds\n      io.write_bytes((total // 1_000_000_000).to_u64, IO::ByteFormat::BigEndian)\n      io.write_bytes((total % 1_000_000_000).to_u32, IO::ByteFormat::BigEndian)\n    end"
            )
            .unwrap();
        }
        Type::UInt8
        | Type::Int8
        | Type::UInt16
        | Type::Int16
        | Type::UInt32
        | Type::Int32
        | Type::UInt64
        | Type::Int64
        | Type::Float32
        | Type::Float64 => {
            writeln!(
                out,
                "    def lift(value : {ty}) : {ty}\n      value\n    end",
                ty = info.ty
            )
            .unwrap();
            writeln!(
                out,
                "    def lower(value : {ty}) : {ty}\n      value\n    end",
                ty = info.ty
            )
            .unwrap();
            match ty.ty {
                Type::UInt8 => {
                    writeln!(
                        out,
                        "    def read(io : IO) : UInt8\n      io.read_byte.not_nil!\n    end"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "    def write(io : IO, value : UInt8) : Nil\n      io.write_byte(value)\n    end"
                    )
                    .unwrap();
                }
                Type::Int8 => {
                    writeln!(
                        out,
                        "    def read(io : IO) : Int8\n      io.read_byte.not_nil!.to_i8!\n    end"
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "    def write(io : IO, value : Int8) : Nil\n      io.write_byte(value.to_u8!)\n    end"
                    )
                    .unwrap();
                }
                _ => {
                    writeln!(
                        out,
                        "    def read(io : IO) : {ty}\n      io.read_bytes({ty}, IO::ByteFormat::BigEndian)\n    end",
                        ty = info.ty
                    )
                    .unwrap();
                    writeln!(
                        out,
                        "    def write(io : IO, value : {ty}) : Nil\n      io.write_bytes(value, IO::ByteFormat::BigEndian)\n    end",
                        ty = info.ty
                    )
                    .unwrap();
                }
            }
        }
        _ => unreachable!("compound types are not Simple type definitions"),
    }
    let size_body = match &ty.ty {
        Type::String => Some("4 + value.bytesize".to_string()),
        Type::Bytes => Some("4 + value.size".to_string()),
        other => fixed_size(other).map(|size| size.to_string()),
    };
    if let Some(body) = size_body {
        emit_allocation_size(out, &format!("value : {}", info.ty), &body);
    }
    finish(out, ctx, ty);
}

fn emit_boxed(out: &mut String, ctx: &Context<'_>, self_ty: &TypeNode, inner: &TypeNode) {
    if !start(out, ctx, self_ty) {
        return;
    }
    let inner_info = ctx.type_info(inner);
    let info = ctx.type_info(self_ty);
    writeln!(
        out,
        "    def lift(buf : UniFFI::RustBuffer) : {}\n      {}.lift(buf)\n    end",
        info.ty, inner_info.converter
    )
    .unwrap();
    writeln!(
        out,
        "    def lower(value : {}) : UniFFI::RustBuffer\n      {}.lower(value)\n    end",
        info.ty, inner_info.converter
    )
    .unwrap();
    writeln!(
        out,
        "    def read(io : IO) : {}\n      {}\n    end",
        info.ty,
        inner_info.read("io")
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {}) : Nil\n      {}\n    end",
        info.ty,
        inner_info.write("io", "value")
    )
    .unwrap();
    emit_allocation_size(
        out,
        &format!("value : {}", info.ty),
        &inner_info.allocation_size("value"),
    );
    finish(out, ctx, self_ty);
}

fn emit_optional(out: &mut String, ctx: &Context<'_>, self_ty: &TypeNode, inner: &TypeNode) {
    if !start(out, ctx, self_ty) {
        return;
    }
    let info = ctx.type_info(self_ty);
    let inner_info = ctx.type_info(inner);
    buffer_lift_lower(out, ctx, self_ty);
    writeln!(
        out,
        "    def read(io : IO) : {ty}\n      tag = io.read_byte.not_nil!\n      return nil if tag == 0_u8\n      {read}\n    end",
        ty = info.ty,
        read = inner_info.read("io")
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {ty}) : Nil\n      if value.nil?\n        io.write_byte(0_u8)\n      else\n        io.write_byte(1_u8)\n        {write}\n      end\n    end",
        ty = info.ty,
        write = inner_info.write("io", "value")
    )
    .unwrap();
    let body = format!(
        "size = 1\nunless value.nil?\n  size += {}\nend\nsize",
        inner_info.allocation_size("value")
    );
    emit_allocation_size(out, &format!("value : {}", info.ty), &body);
    finish(out, ctx, self_ty);
}

fn emit_sequence(out: &mut String, ctx: &Context<'_>, self_ty: &TypeNode, inner: &TypeNode) {
    if !start(out, ctx, self_ty) {
        return;
    }
    let info = ctx.type_info(self_ty);
    let inner_info = ctx.type_info(inner);
    buffer_lift_lower(out, ctx, self_ty);
    writeln!(
        out,
        "    def read(io : IO) : {ty}\n      length = io.read_bytes(Int32, IO::ByteFormat::BigEndian)\n      result = {ty}.new(length)\n      length.times {{ result << {read} }}\n      result\n    end",
        ty = info.ty,
        read = inner_info.read("io")
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {ty}) : Nil\n      io.write_bytes(value.size, IO::ByteFormat::BigEndian)\n      value.each {{ |item| {write} }}\n    end",
        ty = info.ty,
        write = inner_info.write("io", "item")
    )
    .unwrap();
    let body = format!(
        "size = 4\nvalue.each {{ |item| size += {} }}\nsize",
        inner_info.allocation_size("item")
    );
    emit_allocation_size(out, &format!("value : {}", info.ty), &body);
    finish(out, ctx, self_ty);
}

fn emit_set(out: &mut String, ctx: &Context<'_>, self_ty: &TypeNode, inner: &TypeNode) {
    if !start(out, ctx, self_ty) {
        return;
    }
    let info = ctx.type_info(self_ty);
    let inner_info = ctx.type_info(inner);
    buffer_lift_lower(out, ctx, self_ty);
    writeln!(
        out,
        "    def read(io : IO) : {ty}\n      length = io.read_bytes(Int32, IO::ByteFormat::BigEndian)\n      result = {ty}.new\n      length.times {{ result << {read} }}\n      result\n    end",
        ty = info.ty,
        read = inner_info.read("io")
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {ty}) : Nil\n      io.write_bytes(value.size.to_i32, IO::ByteFormat::BigEndian)\n      value.each {{ |item| {write} }}\n    end",
        ty = info.ty,
        write = inner_info.write("io", "item")
    )
    .unwrap();
    let body = format!(
        "size = 4\nvalue.each {{ |item| size += {} }}\nsize",
        inner_info.allocation_size("item")
    );
    emit_allocation_size(out, &format!("value : {}", info.ty), &body);
    finish(out, ctx, self_ty);
}

fn emit_map(
    out: &mut String,
    ctx: &Context<'_>,
    self_ty: &TypeNode,
    key: &TypeNode,
    value: &TypeNode,
) {
    if !start(out, ctx, self_ty) {
        return;
    }
    let info = ctx.type_info(self_ty);
    let key_info = ctx.type_info(key);
    let value_info = ctx.type_info(value);
    buffer_lift_lower(out, ctx, self_ty);
    writeln!(
        out,
        "    def read(io : IO) : {ty}\n      length = io.read_bytes(Int32, IO::ByteFormat::BigEndian)\n      result = {ty}.new\n      length.times do\n        k = {key_read}\n        v = {value_read}\n        result[k] = v\n      end\n      result\n    end",
        ty = info.ty,
        key_read = key_info.read("io"),
        value_read = value_info.read("io")
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {ty}) : Nil\n      io.write_bytes(value.size.to_i32, IO::ByteFormat::BigEndian)\n      value.each do |k, v|\n        {key_write}\n        {value_write}\n      end\n    end",
        ty = info.ty,
        key_write = key_info.write("io", "k"),
        value_write = value_info.write("io", "v")
    )
    .unwrap();
    let body = format!(
        "size = 4\nvalue.each do |k, v|\n  size += {}\n  size += {}\nend\nsize",
        key_info.allocation_size("k"),
        value_info.allocation_size("v")
    );
    emit_allocation_size(out, &format!("value : {}", info.ty), &body);
    finish(out, ctx, self_ty);
}

fn emit_custom(out: &mut String, ctx: &Context<'_>, custom: &crate::pipeline::CustomType) {
    if !start(out, ctx, &custom.self_type) {
        return;
    }
    let builtin = ctx.type_info(&custom.builtin);
    let ty = ctx.type_info(&custom.self_type).ty;
    let config = ctx.config.custom_types.get(&custom.name);
    let into = config
        .and_then(|config| config.into_custom.clone())
        .unwrap_or_else(|| "{}".to_string());
    let from = config
        .and_then(|config| config.from_custom.clone())
        .unwrap_or_else(|| "{}".to_string());
    let into_expr = |expression: &str| into.replace("{}", expression);
    let from_expr = |expression: &str| from.replace("{}", expression);

    writeln!(
        out,
        "    def lift(raw : {}) : {ty}\n      value = {}.lift(raw)\n      {}\n    end",
        builtin.ffi,
        builtin.converter,
        into_expr("value")
    )
    .unwrap();
    writeln!(
        out,
        "    def lower(value : {ty}) : {}\n      builtin = {}\n      {}.lower(builtin)\n    end",
        builtin.ffi,
        from_expr("value"),
        builtin.converter
    )
    .unwrap();
    writeln!(
        out,
        "    def read(io : IO) : {ty}\n      value = {}.read(io)\n      {}\n    end",
        builtin.converter,
        into_expr("value")
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {ty}) : Nil\n      builtin = {}\n      {}.write(io, builtin)\n    end",
        from_expr("value"),
        builtin.converter
    )
    .unwrap();
    let body = format!(
        "builtin = {}\n{}.allocation_size(builtin)",
        from_expr("value"),
        builtin.converter
    );
    emit_allocation_size(out, &format!("value : {ty}"), &body);
    if custom.self_type.is_used_as_error {
        writeln!(
            out,
            "    # Errors use `lift_exception`/`lower_error`; delegate to the builtin\n    # error type and apply the configured conversion.\n    def lift_exception(buf : UniFFI::RustBuffer) : Exception\n      value = {}.lift_exception(buf)\n      {}\n    end",
            builtin.converter,
            into_expr("value")
        )
        .unwrap();
        let lower_method = match &custom.builtin.ty {
            crate::pipeline::Type::Interface { .. }
            | crate::pipeline::Type::CallbackInterface { .. } => "lower_error",
            _ => "lower",
        };
        writeln!(
            out,
            "    def lower_error(value : {ty}) : UniFFI::RustBuffer\n      builtin = {from}\n      {}.{lower_method}(builtin)\n    end",
            builtin.converter,
            from = from_expr("value")
        )
        .unwrap();
    }
    finish(out, ctx, &custom.self_type);
}

/// Used by records to name a field consistently.
pub fn field_ident(name: &str) -> String {
    member_name(name)
}
