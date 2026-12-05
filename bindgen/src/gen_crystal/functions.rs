//! Rendering of callables (functions, constructors, methods).

use std::fmt::Write;

use crate::pipeline::names::{escape, member_name};
use crate::pipeline::{Argument, Callable, DefaultValue, Literal, Type, TypeNode};

use super::Context;

/// Crystal argument list for a callable.
pub fn arg_list(callable: &Callable, ctx: &Context<'_>) -> String {
    let mut args = Vec::new();
    let trailing_defaults = trailing_default_count(&callable.arguments);
    for (index, arg) in callable.arguments.iter().enumerate() {
        let info = ctx.type_info(&arg.ty);
        let has_default = index >= callable.arguments.len() - trailing_defaults;
        let mut item = format!("{} : {}", member_name(&arg.name), info.ty);
        if has_default {
            if let Some(default) = default_expr(arg, &info.ty) {
                item.push_str(" = ");
                item.push_str(&default);
            }
        }
        args.push(item);
    }
    args.join(", ")
}

/// Number of trailing arguments that can carry a Crystal default value.
///
/// Crystal requires defaulted parameters to come last, while UDL allows a
/// defaulted field anywhere. Non-trailing defaults are emitted as required
/// parameters.
fn trailing_default_count(arguments: &[Argument]) -> usize {
    arguments
        .iter()
        .rev()
        .take_while(|arg| arg.default.is_some() || arg.optional)
        .count()
}

pub fn default_expr(arg: &Argument, crystal_ty: &str) -> Option<String> {
    if let Some(default) = &arg.default {
        return Some(literal_expr(default, crystal_ty));
    }
    if arg.optional {
        return Some("nil".to_string());
    }
    None
}

fn literal_expr(value: &DefaultValue, crystal_ty: &str) -> String {
    match value {
        DefaultValue::Default(_) => type_default(crystal_ty),
        DefaultValue::Literal(literal) => match literal {
            Literal::Boolean(value) => value.to_string(),
            Literal::String(value) => format!("{value:?}"),
            Literal::UInt(value, _, _) => value.to_string(),
            Literal::Int(value, _, _) => value.to_string(),
            Literal::Float(value, _) => value.clone(),
            Literal::Enum(name, _) => {
                // Enum defaults are rendered relative to the enum type.
                if let Some((enum_ty, _)) = crystal_ty.split_once("::") {
                    format!("{enum_ty}::{name}")
                } else {
                    format!("{crystal_ty}::{name}")
                }
            }
            Literal::EmptySequence => format!("{crystal_ty}.new"),
            Literal::EmptyMap => format!("{crystal_ty}.new"),
            Literal::EmptySet => format!("{crystal_ty}.new"),
            Literal::None => "nil".to_string(),
            Literal::Some { inner } => literal_expr(inner, crystal_ty.trim_end_matches('?')),
        },
    }
}

fn type_default(crystal_ty: &str) -> String {
    if crystal_ty.ends_with('?') {
        "nil".into()
    } else if crystal_ty.starts_with("Array(")
        || crystal_ty.starts_with("Set(")
        || crystal_ty.starts_with("Hash(")
    {
        format!("{crystal_ty}.new")
    } else {
        match crystal_ty {
            "Bool" => "false".into(),
            "String" => "\"\"".into(),
            "Bytes" => "Bytes.empty".into(),
            "Time" => "Time.unix(0)".into(),
            "Time::Span" => "Time::Span.zero".into(),
            _ => "0".into(),
        }
    }
}

/// Split a lowered argument into its Crystal expression for the FFI call.
pub fn lower_argument(arg: &Argument, ctx: &Context<'_>) -> String {
    let info = ctx.type_info(&arg.ty);
    let name = member_name(&arg.name);
    // Borrowed byte slices take the zero-copy `ForeignBytes` path.
    if is_borrowed_bytes(arg) {
        return format!("UniFFI::ForeignBytes.new({name}.to_slice)");
    }
    info.lower(&name)
}

fn is_borrowed_bytes(arg: &Argument) -> bool {
    arg.is_borrowed_bytes()
}

/// Render the FFI call plus call-status handling into `out`.
///
/// Lowered arguments are assigned to locals before the call. Passing a
/// struct-returning call (e.g. `FfiConverterString.lower(name)`) directly as a
/// `lib` argument crashes the Crystal 1.22 codegen ("Module validation failed:
/// Referring to an instruction in another function"), so keep the calls apart.
///
/// `receiver` is the already-lowered FFI value for the `uniffi_self` argument:
/// a cloned object handle (`clone_handle.value`) or a serialized value
/// (`FfiConverterTypeX.lower(self)`). It is consumed by Rust.
pub fn emit_call(
    out: &mut String,
    ctx: &Context<'_>,
    callable: &Callable,
    receiver: Option<&str>,
    indent: &str,
) {
    let mut names = lower_arguments(out, ctx, callable, receiver, indent);
    names.push("status".to_string());

    let call = format!(
        "{}.{}({})",
        ctx.lib_name(),
        callable.ffi_func.0,
        names.join(", ")
    );
    let throws = callable.throws_type.ty.as_ref();

    match throws {
        Some(error_ty) => {
            let info = ctx.type_info(error_ty);
            writeln!(
                out,
                "{indent}result = Ffi.rust_call_with_error(->(buf : UniFFI::RustBuffer) {{ {}.lift_exception(buf) }}) do |status|",
                info.converter
            )
            .unwrap();
            writeln!(out, "{indent}  {call}").unwrap();
            writeln!(out, "{indent}end").unwrap();
        }
        None => {
            writeln!(out, "{indent}result = Ffi.rust_call do |status|").unwrap();
            writeln!(out, "{indent}  {call}").unwrap();
            writeln!(out, "{indent}end").unwrap();
        }
    }
}

/// Lower the callable arguments into locals and return their names.
///
/// Locals are required: passing a struct-returning call directly as a `lib`
/// argument crashes the Crystal 1.22 codegen.
fn lower_arguments(
    out: &mut String,
    ctx: &Context<'_>,
    callable: &Callable,
    receiver: Option<&str>,
    indent: &str,
) -> Vec<String> {
    let ffi_args = ctx
        .ffi_function(&callable.ffi_func.0)
        .map(|function| function.arguments.clone())
        .unwrap_or_default();

    let mut names = Vec::new();
    if ffi_args.is_empty() {
        for (index, arg) in callable.arguments.iter().enumerate() {
            let local = format!("uniffi_arg_{index}");
            writeln!(out, "{indent}{local} = {}", lower_argument(arg, ctx)).unwrap();
            names.push(local);
        }
        return names;
    }

    let mut next_declared = 0;
    for (index, ffi_arg) in ffi_args.iter().enumerate() {
        let local = format!("uniffi_arg_{index}");
        if ffi_arg.name == "uniffi_self" {
            let receiver =
                receiver.unwrap_or_else(|| panic!("missing receiver for {}", callable.ffi_func.0));
            writeln!(out, "{indent}{local} = {receiver}").unwrap();
        } else {
            let arg = callable
                .arguments
                .iter()
                .position(|arg| arg.name == ffi_arg.name || arg.orig_name == ffi_arg.name)
                .unwrap_or_else(|| {
                    let position = next_declared;
                    next_declared += 1;
                    position
                });
            next_declared = next_declared.max(arg + 1);
            let arg = &callable.arguments[arg];
            writeln!(out, "{indent}{local} = {}", lower_argument(arg, ctx)).unwrap();
        }
        names.push(local);
    }
    names
}

/// Render an async callable: start the Rust future, drive it from the current
/// fiber, then lift the result. `ensure` frees the future on cancellation.
pub fn emit_async_body(
    out: &mut String,
    ctx: &Context<'_>,
    callable: &Callable,
    receiver: Option<&str>,
    indent: &str,
) {
    let async_data = callable
        .async_data
        .as_ref()
        .expect("async body requires async data");
    let args = lower_arguments(out, ctx, callable, receiver, indent);
    let lib = ctx.lib_name();

    writeln!(
        out,
        "{indent}future_handle = {lib}.{}({})",
        callable.ffi_func.0,
        args.join(", ")
    )
    .unwrap();
    writeln!(out, "{indent}begin").unwrap();
    writeln!(out, "{indent}  loop do").unwrap();
    writeln!(
        out,
        "{indent}    uniffi_waiter, uniffi_channel = UniFFI::AsyncRuntime.instance.register"
    )
    .unwrap();
    writeln!(
        out,
        "{indent}    {lib}.{}(future_handle, UniFFI::RUST_FUTURE_CONTINUATION, uniffi_waiter)",
        async_data.ffi_rust_future_poll.0
    )
    .unwrap();
    writeln!(
        out,
        "{indent}    uniffi_poll_result = uniffi_channel.receive"
    )
    .unwrap();
    writeln!(
        out,
        "{indent}    UniFFI::AsyncRuntime.instance.unregister(uniffi_waiter)"
    )
    .unwrap();
    writeln!(
        out,
        "{indent}    break if uniffi_poll_result == UniFFI::RUST_FUTURE_POLL_READY"
    )
    .unwrap();
    writeln!(out, "{indent}  end").unwrap();

    let complete = format!(
        "{lib}.{}(future_handle, status)",
        async_data.ffi_rust_future_complete.0
    );
    match &callable.throws_type.ty {
        Some(error_ty) => {
            let info = ctx.type_info(error_ty);
            writeln!(
                out,
                "{indent}  result = Ffi.rust_call_with_error(->(buf : UniFFI::RustBuffer) {{ {}.lift_exception(buf) }}) do |status|",
                info.converter
            )
            .unwrap();
            writeln!(out, "{indent}    {complete}").unwrap();
            writeln!(out, "{indent}  end").unwrap();
        }
        None => {
            writeln!(out, "{indent}  result = Ffi.rust_call do |status|").unwrap();
            writeln!(out, "{indent}    {complete}").unwrap();
            writeln!(out, "{indent}  end").unwrap();
        }
    }
    writeln!(out, "{indent}ensure").unwrap();
    writeln!(
        out,
        "{indent}  {lib}.{}(future_handle)",
        async_data.ffi_rust_future_free.0
    )
    .unwrap();
    writeln!(out, "{indent}end").unwrap();
}

/// Render a free function that returns a Rust future.
pub fn emit_async_function(
    out: &mut String,
    ctx: &Context<'_>,
    function: &crate::pipeline::Function,
) {
    let callable = &function.callable;
    let name = escape(&callable.name);
    let ret = return_type_name(ctx, callable);
    crate::gen_crystal::records::emit_doc(out, "  ", &function.docstring);
    writeln!(
        out,
        "  def self.{name}{} : {ret}",
        arg_suffix(callable, ctx)
    )
    .unwrap();
    emit_async_body(out, ctx, callable, None, "    ");
    emit_return_lift(out, ctx, &callable.return_type.ty, "    ");
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

/// Render the conversion of the FFI return value.
pub fn emit_return_lift(
    out: &mut String,
    ctx: &Context<'_>,
    return_type: &Option<TypeNode>,
    indent: &str,
) {
    match return_type {
        Some(ty) => {
            let info = ctx.type_info(ty);
            writeln!(out, "{indent}{}", info.lift("result")).unwrap();
        }
        None => {
            writeln!(out, "{indent}nil").unwrap();
        }
    }
}

/// Render a free function.
pub fn emit_free_function(
    out: &mut String,
    ctx: &Context<'_>,
    function: &crate::pipeline::Function,
) {
    let callable = &function.callable;
    let name = escape(&callable.name);
    let ret = return_type_name(ctx, callable);
    crate::gen_crystal::records::emit_doc(out, "  ", &function.docstring);
    writeln!(
        out,
        "  def self.{name}{} : {ret}",
        arg_suffix(callable, ctx)
    )
    .unwrap();
    emit_call(out, ctx, callable, None, "    ");
    emit_return_lift(out, ctx, &callable.return_type.ty, "    ");
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

/// `(...)` for callables with arguments, nothing for zero-argument callables.
pub fn arg_suffix(callable: &Callable, ctx: &Context<'_>) -> String {
    let args = arg_list(callable, ctx);
    if args.is_empty() {
        String::new()
    } else {
        format!("({args})")
    }
}

/// Lower an exception into the `RustCallStatus.error_buf` payload.
///
/// Enum errors serialize themselves; object and trait errors are a handle
/// packed into a buffer (`LowerError` = `lower_into_rust_buffer` on the Rust
/// side).
pub fn lower_error_expr(ctx: &Context<'_>, ty: &TypeNode, expr: &str) -> String {
    let info = ctx.type_info(ty);
    match &ty.ty {
        Type::Interface { .. } | Type::CallbackInterface { .. } => {
            format!("{}.lower_error({expr})", info.converter)
        }
        _ => format!("{}.lower({expr})", info.converter),
    }
}

pub fn return_type_name(ctx: &Context<'_>, callable: &Callable) -> String {
    match &callable.return_type.ty {
        Some(ty) => ctx.type_info(ty).ty,
        None => "Nil".to_string(),
    }
}

/// Helper used by records/enums/objects for their `Result`-like methods.
pub fn is_void(ty: &Option<TypeNode>) -> bool {
    ty.is_none()
}

/// True when the type definition is a flat enum (no associated data).
pub fn is_flat_enum(ty: &Type) -> bool {
    matches!(ty, Type::Enum { .. })
}
