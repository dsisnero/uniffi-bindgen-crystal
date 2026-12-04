//! Rendering of callback interfaces: Crystal objects invoked from Rust.

use std::fmt::Write;

use crate::pipeline::names::{member_name, type_name};
use crate::pipeline::types::type_info;
use crate::pipeline::{CallbackInterface, FfiDefinition, FfiType, VTable, VTableMethod};

use super::functions::{arg_suffix, return_type_name};
use super::records::emit_doc;
use super::Context;

pub fn emit_callback_interface(out: &mut String, ctx: &Context<'_>, callback: &CallbackInterface) {
    let name = type_name(&callback.name);
    let dispatch = format!("{name}Callback");
    let canonical = &callback.self_type.canonical_name;

    emit_interface_module(
        out,
        ctx,
        &name,
        &callback.docstring,
        "Implement this module (and `include` it) to provide the Rust-side",
        &callback.methods,
    );
    emit_dispatch_module(out, ctx, &callback.vtable, &name, &dispatch);
    emit_converter(out, ctx, &name, &dispatch, canonical, true);
}

/// Emit the `module` users include to implement a foreign interface.
pub fn emit_interface_module(
    out: &mut String,
    ctx: &Context<'_>,
    name: &str,
    docstring: &Option<String>,
    comment: &str,
    methods: &[crate::pipeline::Method],
) {
    emit_doc(out, "  ", docstring);
    writeln!(out, "  # {comment}").unwrap();
    writeln!(out, "  # implementation of `{name}`.").unwrap();
    writeln!(out, "  module {name}").unwrap();
    for method in methods {
        emit_doc(out, "    ", &method.docstring);
        writeln!(
            out,
            "    abstract def {}{} : {}",
            member_name(&method.callable.name),
            arg_suffix(&method.callable, ctx),
            return_type_name(ctx, &method.callable)
        )
        .unwrap();
    }
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

fn vtable_struct_name(ctx: &Context<'_>, vtable: &VTable) -> String {
    match &vtable.struct_type {
        FfiType::Struct(name) => format!("{}::{}", ctx.lib_name(), name.0),
        other => panic!("unexpected vtable struct type: {other:?}"),
    }
}

fn ffi_function_type<'a>(
    ctx: &'a Context<'_>,
    method: &VTableMethod,
) -> &'a crate::pipeline::FfiFunctionType {
    let FfiType::Function(name) = &method.ffi_type else {
        panic!("unexpected vtable method type: {:?}", method.ffi_type);
    };
    ctx.namespace
        .ffi_definitions
        .iter()
        .find_map(|definition| match definition {
            FfiDefinition::FunctionType(function) if &function.name == name => Some(function),
            _ => None,
        })
        .expect("vtable function type is defined")
}

pub fn emit_dispatch_module(
    out: &mut String,
    ctx: &Context<'_>,
    vtable: &VTable,
    name: &str,
    dispatch: &str,
) {
    let vtable_type = vtable_struct_name(ctx, vtable);
    let lib = ctx.lib_name();

    writeln!(out, "  module {dispatch}").unwrap();
    writeln!(out, "    extend self").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    # Strong references to Crystal implementations, keyed by the handle Rust holds."
    )
    .unwrap();
    writeln!(out, "    HANDLES = UniFFI::HandleMap({name}).new").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    # Rust keeps this pointer for the lifetime of the process, so it must be"
    )
    .unwrap();
    writeln!(out, "    # heap allocated rather than a stack local.").unwrap();
    writeln!(
        out,
        "    VTABLE : Pointer({vtable_type}) = Pointer({vtable_type}).malloc(1)"
    )
    .unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    def register : Nil").unwrap();
    writeln!(
        out,
        "      # Write through the pointer: `VTABLE.value` would copy the struct and\n      # the assignments would be lost."
    )
    .unwrap();
    writeln!(out, "      vtable = VTABLE").unwrap();
    writeln!(
        out,
        "      vtable.value.uniffi_free = ->(handle : UInt64) {{ HANDLES.free(handle); nil }}"
    )
    .unwrap();
    writeln!(
        out,
        "      vtable.value.uniffi_clone = ->(handle : UInt64) {{ HANDLES.clone(handle) }}"
    )
    .unwrap();
    for (index, method) in vtable.methods.iter().enumerate() {
        let ffi = ffi_function_type(ctx, method);
        let params = proc_params(ffi, ctx);
        let args = proc_args(ffi);
        // Call the dispatcher through its module constant: a bare `dispatch_N`
        // would capture `self` in the proc literal, and Crystal only passes the
        // function pointer across the C ABI, so the captured environment would
        // be null when Rust invokes the callback.
        writeln!(
            out,
            "      vtable.value.{} = ->({params}) {{ {dispatch}.dispatch_{index}({args}) }}",
            c_field_name(&method.callable.name)
        )
        .unwrap();
    }
    writeln!(out, "      {lib}.{}(VTABLE)", vtable.init_fn.0).unwrap();
    writeln!(out, "      nil").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();

    for (index, method) in vtable.methods.iter().enumerate() {
        emit_dispatch_method(out, ctx, method, index);
    }
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

fn emit_dispatch_method(out: &mut String, ctx: &Context<'_>, method: &VTableMethod, index: usize) {
    let ffi = ffi_function_type(ctx, method);
    let callable = &method.callable;

    let params = proc_params(ffi, ctx);
    writeln!(out, "    def dispatch_{index}({params}) : Nil").unwrap();

    let handle_param = ffi
        .arguments
        .first()
        .map(|arg| ffi_param_name(&arg.name))
        .unwrap_or_else(|| "uniffi_handle".to_string());
    writeln!(out, "      object = HANDLES.get({handle_param})").unwrap();

    let lifted: Vec<String> = callable
        .arguments
        .iter()
        .enumerate()
        .map(|(arg_index, arg)| {
            let ffi_arg = ffi.arguments.get(arg_index + 1);
            let param = ffi_arg
                .map(|a| ffi_param_name(&a.name))
                .unwrap_or_else(|| member_name(&arg.name));
            type_info(&arg.ty, &ctx.namespace.name).lift(&param)
        })
        .collect();

    let call = format!(
        "object.{}({})",
        member_name(&callable.name),
        lifted.join(", ")
    );

    let out_param = ffi
        .arguments
        .iter()
        .find(|arg| arg.name == "uniffi_out_return")
        .map(|arg| ffi_param_name(&arg.name));

    match &callable.return_type.ty {
        Some(return_ty) if out_param.is_some() => {
            let info = type_info(return_ty, &ctx.namespace.name);
            writeln!(out, "      uniffi_result = {call}").unwrap();
            writeln!(
                out,
                "      {}.value = {}",
                out_param.unwrap(),
                info.lower("uniffi_result")
            )
            .unwrap();
        }
        Some(_) => {
            writeln!(out, "      {call}").unwrap();
        }
        None => {
            writeln!(out, "      {call}").unwrap();
        }
    }

    let status_param = "uniffi_out_err".to_string();
    writeln!(
        out,
        "      {status_param}.value.code = UniFFI::CALL_SUCCESS"
    )
    .unwrap();

    if let Some(error_ty) = &callable.throws_type.ty {
        let error_info = type_info(error_ty, &ctx.namespace.name);
        writeln!(out, "    rescue ex : {}", error_info.ty).unwrap();
        writeln!(out, "      {status_param}.value.code = UniFFI::CALL_ERROR").unwrap();
        writeln!(
            out,
            "      {status_param}.value.error_buf = {}",
            error_info.lower("ex")
        )
        .unwrap();
    }
    writeln!(out, "    rescue ex").unwrap();
    writeln!(
        out,
        "      # Unexpected exceptions travel as a plain UTF-8 message buffer."
    )
    .unwrap();
    writeln!(
        out,
        "      {status_param}.value.code = UniFFI::CALL_UNEXPECTED_ERROR"
    )
    .unwrap();
    writeln!(
        out,
        "      {status_param}.value.error_buf = Ffi.rustbuffer_from_bytes((ex.message || ex.class.name).to_slice)"
    )
    .unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
}

pub fn emit_converter(
    out: &mut String,
    ctx: &Context<'_>,
    name: &str,
    dispatch: &str,
    canonical: &str,
    can_lift: bool,
) {
    if ctx.converter_emitted(canonical) {
        return;
    }
    writeln!(out, "  module FfiConverter{canonical}").unwrap();
    writeln!(out, "    extend self").unwrap();
    writeln!(
        out,
        "    # Transfer one reference to Rust; Rust frees it through the vtable."
    )
    .unwrap();
    writeln!(
        out,
        "    def lower(value : {name}) : UInt64\n      {dispatch}::HANDLES.insert(value)\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    # Callback interfaces are implemented on the foreign side; Rust never"
    )
    .unwrap();
    writeln!(out, "    # sends one back.").unwrap();
    if can_lift {
        writeln!(
            out,
            "    def lift(handle : UInt64) : {name}\n      raise UniFFI::InternalError.new(\"cannot lift foreign callback interface {name}\")\n    end"
        )
        .unwrap();
        writeln!(
            out,
            "    def read(io : IO) : {name}\n      raise UniFFI::InternalError.new(\"cannot deserialize foreign callback interface {name}\")\n    end"
        )
        .unwrap();
    }
    writeln!(
        out,
        "    def write(io : IO, value : {name}) : Nil\n      io.write_bytes(lower(value), UInt64, IO::ByteFormat::BigEndian)\n    end"
    )
    .unwrap();
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
    ctx.mark_converter(canonical);
}

/// Crystal-side parameter name for an FFI argument (escapes keywords like `out`).
fn ffi_param_name(name: &str) -> String {
    match name {
        "uniffi_out_return" => "uniffi_out_return".to_string(),
        "uniffi_out_err" => "uniffi_out_err".to_string(),
        "uniffi_handle" => "uniffi_handle".to_string(),
        other => member_name(other),
    }
}

/// Struct field name for a vtable method (`answer_or_fail` stays as-is).
fn c_field_name(name: &str) -> String {
    member_name(name)
}

fn crystal_ffi_type(ty: &FfiType, ctx: &Context<'_>) -> String {
    crate::pipeline::ffi::ffi_type_name(ty, &ctx.namespace.name)
}

fn proc_args(ffi: &crate::pipeline::FfiFunctionType) -> String {
    let mut args: Vec<String> = ffi
        .arguments
        .iter()
        .map(|arg| ffi_param_name(&arg.name))
        .collect();
    if ffi.has_rust_call_status_arg {
        args.push("uniffi_out_err".to_string());
    }
    args.join(", ")
}

fn proc_params(ffi: &crate::pipeline::FfiFunctionType, ctx: &Context<'_>) -> String {
    let mut params: Vec<String> = ffi
        .arguments
        .iter()
        .map(|arg| {
            format!(
                "{} : {}",
                ffi_param_name(&arg.name),
                crystal_ffi_type(&arg.ty, ctx)
            )
        })
        .collect();
    if ffi.has_rust_call_status_arg {
        params.push("uniffi_out_err : UniFFI::RustCallStatus*".to_string());
    }
    params.join(", ")
}
