//! Rendering of trait interfaces (`[Trait, WithForeign]`).
//!
//! A trait interface has two sides:
//! - Rust implementations reach Crystal as an owned handle, wrapped in a
//!   generated `...Ref` class that calls the Rust scaffolding functions.
//! - Crystal implementations `include` the generated module and are passed to
//!   Rust through the vtable, exactly like callback interfaces.
//!
//! Both satisfy the same Crystal module type, so function signatures can use
//! the module name for arguments and results.

use std::fmt::Write;

use crate::pipeline::names::{member_name, type_name};
use crate::pipeline::Interface;

use super::callbacks;
use super::functions::{arg_suffix, emit_call, emit_return_lift, return_type_name};
use super::records::emit_doc;
use super::Context;

pub fn emit_trait_interface(out: &mut String, ctx: &Context<'_>, interface: &Interface) {
    let name = type_name(&interface.name);
    let reference = format!("{name}Ref");
    let dispatch = format!("{name}Vtable");

    callbacks::emit_interface_module(
        out,
        ctx,
        &name,
        &interface.docstring,
        "Implement this module (and `include` it) to provide a Crystal",
        &interface.methods,
    );

    emit_reference_class(out, ctx, interface, &name, &reference, &dispatch);

    if let Some(vtable) = &interface.vtable {
        callbacks::emit_dispatch_module(out, ctx, vtable, &name, &dispatch);
    }

    emit_converter(out, ctx, interface, &reference, &dispatch);
}

fn emit_reference_class(
    out: &mut String,
    ctx: &Context<'_>,
    interface: &Interface,
    name: &str,
    reference: &str,
    dispatch: &str,
) {
    let clone_fn = interface.ffi_func_clone.0.clone();
    let free_fn = interface.ffi_func_free.0.clone();
    let lib = ctx.lib_name();
    let has_vtable = interface.vtable.is_some();
    let is_error = interface.self_type.is_used_as_error;

    writeln!(out, "  # Rust implementation of the `{name}` trait.").unwrap();
    if is_error {
        writeln!(out, "  class {reference} < Exception").unwrap();
    } else {
        writeln!(out, "  class {reference}").unwrap();
    }
    if interface.uniffi_trait_methods.ord_cmp.is_some() {
        writeln!(out, "    include Comparable({reference})").unwrap();
    }
    writeln!(out, "    include {name}").unwrap();
    writeln!(out, "    @handle : UniFFI::Handle").unwrap();
    writeln!(out, "    @closed = Atomic(Bool).new(false)").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    # Adopts one Rust `Arc<dyn {name}>` reference encoded in `handle`."
    )
    .unwrap();
    writeln!(out, "    def self.wrap(handle : UniFFI::Handle) : self").unwrap();
    writeln!(out, "      new(handle)").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    protected def initialize(@handle : UniFFI::Handle)"
    )
    .unwrap();
    if is_error {
        writeln!(out, "      super({name:?})").unwrap();
    }
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    def closed? : Bool").unwrap();
    writeln!(out, "      @closed.get").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();

    if has_vtable {
        writeln!(
            out,
            "    # Rust uses pointer-valued (even) handles for its own objects and odd"
        )
        .unwrap();
        writeln!(
            out,
            "    # handles for foreign implementations. Both arrive here because a trait"
        )
        .unwrap();
        writeln!(out, "    # object can round-trip through Rust unchanged.").unwrap();
        writeln!(out, "    def foreign? : Bool").unwrap();
        writeln!(out, "      @handle.value.odd?").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
        writeln!(out, "    def crystal_object : {name}").unwrap();
        writeln!(out, "      {dispatch}::HANDLES.get(@handle.value)").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }

    writeln!(out, "    def close : Nil").unwrap();
    writeln!(out, "      return if @closed.swap(true)").unwrap();
    writeln!(out, "      begin").unwrap();
    if has_vtable {
        writeln!(out, "        if foreign?").unwrap();
        writeln!(out, "          {dispatch}::HANDLES.free(@handle.value)").unwrap();
        writeln!(out, "        else").unwrap();
        writeln!(
            out,
            "          Ffi.rust_call {{ |status| {lib}.{free_fn}(@handle.value, status) }}"
        )
        .unwrap();
        writeln!(out, "        end").unwrap();
    } else {
        writeln!(
            out,
            "        Ffi.rust_call {{ |status| {lib}.{free_fn}(@handle.value, status) }}"
        )
        .unwrap();
    }
    writeln!(out, "      rescue").unwrap();
    writeln!(out, "      end").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    def finalize").unwrap();
    writeln!(out, "      close").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    def clone_handle : UniFFI::Handle").unwrap();
    writeln!(
        out,
        "      raise UniFFI::ObjectClosedError.new if @closed.get"
    )
    .unwrap();
    if has_vtable {
        writeln!(out, "      if foreign?").unwrap();
        writeln!(
            out,
            "        UniFFI::Handle.new({dispatch}::HANDLES.clone(@handle.value))"
        )
        .unwrap();
        writeln!(out, "      else").unwrap();
        writeln!(
            out,
            "        handle = Ffi.rust_call {{ |status| {lib}.{clone_fn}(@handle.value, status) }}"
        )
        .unwrap();
        writeln!(out, "        UniFFI::Handle.new(handle)").unwrap();
        writeln!(out, "      end").unwrap();
    } else {
        writeln!(
            out,
            "      handle = Ffi.rust_call {{ |status| {lib}.{clone_fn}(@handle.value, status) }}"
        )
        .unwrap();
        writeln!(out, "      UniFFI::Handle.new(handle)").unwrap();
    }
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();

    for method in &interface.methods {
        let callable = &method.callable;
        emit_doc(out, "    ", &method.docstring);
        writeln!(
            out,
            "    def {}{} : {}",
            member_name(&callable.name),
            arg_suffix(callable, ctx),
            return_type_name(ctx, callable)
        )
        .unwrap();
        if has_vtable {
            let method_name = member_name(&callable.name);
            let forwarded_args = callable
                .arguments
                .iter()
                .map(|arg| crate::pipeline::names::member_name(&arg.name))
                .collect::<Vec<_>>()
                .join(", ");
            writeln!(out, "      if foreign?").unwrap();
            writeln!(
                out,
                "        return crystal_object.{method_name}({forwarded_args})"
            )
            .unwrap();
            writeln!(out, "      end").unwrap();
        }
        if callable.is_async() {
            super::functions::emit_async_body(
                out,
                ctx,
                callable,
                Some("clone_handle.value"),
                "      ",
            );
        } else {
            emit_call(out, ctx, callable, Some("clone_handle.value"), "      ");
        }
        emit_return_lift(out, ctx, &callable.return_type.ty, "      ");
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &interface.uniffi_trait_methods.ord_cmp {
        let ordering = method
            .callable
            .return_type
            .ty
            .as_ref()
            .map(|ty| ctx.type_info(ty).lift("result"))
            .unwrap_or_else(|| "result".to_string());
        writeln!(out, "    # `Ord` trait implementation.").unwrap();
        writeln!(out, "    def <=>(other : {reference}) : Int32").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some("clone_handle.value"),
            "      ",
        );
        writeln!(out, "      {ordering}.to_i32").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }

    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
}

fn emit_converter(
    out: &mut String,
    ctx: &Context<'_>,
    interface: &Interface,
    reference: &str,
    dispatch: &str,
) {
    let name = &type_name(&interface.name);
    let canonical = &interface.self_type.canonical_name;
    let has_vtable = interface.vtable.is_some();
    let is_error = interface.self_type.is_used_as_error;
    if ctx.converter_emitted(canonical) {
        return;
    }
    writeln!(out, "  module FfiConverter{canonical}").unwrap();
    writeln!(out, "    extend self").unwrap();
    writeln!(
        out,
        "    # Rust returned an owned reference: adopt it.\n    def lift(handle : UInt64) : {name}\n      {reference}.wrap(UniFFI::Handle.new(handle))\n    end"
    )
    .unwrap();
    writeln!(out, "    def lower(value : {name}) : UInt64").unwrap();
    writeln!(out, "      case value").unwrap();
    writeln!(out, "      when {reference}").unwrap();
    writeln!(out, "        value.clone_handle.value").unwrap();
    if has_vtable {
        writeln!(out, "      else").unwrap();
        writeln!(out, "        {dispatch}::HANDLES.insert(value)").unwrap();
    } else {
        writeln!(out, "      else").unwrap();
        writeln!(
            out,
            "        raise UniFFI::InternalError.new(\"{name} only has Rust implementations\")"
        )
        .unwrap();
    }
    writeln!(out, "      end").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(
        out,
        "    def read(io : IO) : {name}\n      {reference}.wrap(UniFFI::Handle.new(io.read_bytes(UInt64, IO::ByteFormat::BigEndian)))\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {name}) : Nil\n      io.write_bytes(lower(value), IO::ByteFormat::BigEndian)\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    def allocation_size(value : {name}) : Int32\n      8\n    end"
    )
    .unwrap();
    if is_error {
        writeln!(
            out,
            "    # Rust serializes trait-object errors as a handle inside a RustBuffer.\n    def lift_exception(buf : UniFFI::RustBuffer) : Exception\n      {reference}.wrap(UniFFI::Handle.new(Ffi.lift(buf) {{ |io| io.read_bytes(UInt64, IO::ByteFormat::BigEndian) }}))\n    end"
        )
        .unwrap();
        let lower_error = if ctx.can_lower_in_place() {
            "Ffi.lower_sized(8) { |io| io.write_bytes(lower(value), IO::ByteFormat::BigEndian) }"
        } else {
            "Ffi.lower { |io| io.write_bytes(lower(value), IO::ByteFormat::BigEndian) }"
        };
        writeln!(
            out,
            "    def lower_error(value : {name}) : UniFFI::RustBuffer\n      {lower_error}\n    end"
        )
        .unwrap();
    }
    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();
    ctx.mark_converter(canonical);
}
