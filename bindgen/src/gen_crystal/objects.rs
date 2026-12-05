//! Rendering of UniFFI objects (`Arc<T>`) as Crystal classes.

use std::fmt::Write;

use crate::pipeline::names::{member_name, type_name};
use crate::pipeline::{Constructor, Interface, Method};

use super::functions::{arg_suffix, emit_call, emit_return_lift, return_type_name};
use super::records::emit_doc;
use super::Context;

pub fn emit_object(out: &mut String, ctx: &Context<'_>, interface: &Interface) {
    let name = type_name(&interface.name);
    let clone_fn = interface.ffi_func_clone.0.clone();
    let free_fn = interface.ffi_func_free.0.clone();
    let lib = ctx.lib_name();

    let is_error = interface.self_type.is_used_as_error;
    emit_doc(out, "  ", &interface.docstring);
    if is_error {
        writeln!(out, "  class {name} < Exception").unwrap();
    } else {
        writeln!(out, "  class {name}").unwrap();
    }
    if interface.uniffi_trait_methods.ord_cmp.is_some() {
        writeln!(out, "    include Comparable({name})").unwrap();
    }
    writeln!(out, "    @handle : UniFFI::Handle").unwrap();
    writeln!(out, "    @closed = Atomic(Bool).new(false)").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    # Adopts one Rust `Arc<T>` reference encoded in `handle`."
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
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    def closed? : Bool").unwrap();
    writeln!(out, "      @closed.get").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    # Release the Rust `Arc<T>` reference owned by this object."
    )
    .unwrap();
    writeln!(out, "    def close : Nil").unwrap();
    writeln!(out, "      return if @closed.swap(true)").unwrap();
    writeln!(out, "      begin").unwrap();
    writeln!(
        out,
        "        Ffi.rust_call {{ |status| {lib}.{free_fn}(@handle.value, status) }}"
    )
    .unwrap();
    writeln!(out, "      rescue").unwrap();
    writeln!(
        out,
        "        # Dropping a handle must not raise from a finalizer."
    )
    .unwrap();
    writeln!(out, "      end").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "    def finalize").unwrap();
    writeln!(out, "      close").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
    writeln!(
        out,
        "    # Clone the handle for a call: Rust consumes the clone."
    )
    .unwrap();
    writeln!(out, "    def clone_handle : UniFFI::Handle").unwrap();
    writeln!(
        out,
        "      raise UniFFI::ObjectClosedError.new if @closed.get"
    )
    .unwrap();
    writeln!(
        out,
        "      handle = Ffi.rust_call {{ |status| {lib}.{clone_fn}(@handle.value, status) }}"
    )
    .unwrap();
    writeln!(out, "      UniFFI::Handle.new(handle)").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();

    for constructor in &interface.constructors {
        emit_constructor(out, ctx, constructor);
    }
    for method in &interface.methods {
        emit_method(out, ctx, method);
    }
    emit_trait_methods(out, ctx, interface);

    writeln!(out, "  end").unwrap();
    writeln!(out).unwrap();

    emit_object_converter(out, ctx, interface, &name);
}

fn emit_constructor(out: &mut String, ctx: &Context<'_>, constructor: &Constructor) {
    let callable = &constructor.callable;
    emit_doc(out, "    ", &constructor.docstring);
    let method_name = if callable.is_primary_constructor() {
        "new"
    } else {
        callable.name.as_str()
    };
    writeln!(
        out,
        "    def self.{method_name}{} : self",
        arg_suffix(callable, ctx)
    )
    .unwrap();
    emit_call(out, ctx, callable, None, "      ");
    writeln!(out, "      wrap(UniFFI::Handle.new(result))").unwrap();
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
}

fn emit_method(out: &mut String, ctx: &Context<'_>, method: &Method) {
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
    if callable.is_async() {
        super::functions::emit_async_body(out, ctx, callable, Some("clone_handle.value"), "      ");
    } else {
        emit_call(out, ctx, callable, Some("clone_handle.value"), "      ");
    }
    emit_return_lift(out, ctx, &callable.return_type.ty, "      ");
    writeln!(out, "    end").unwrap();
    writeln!(out).unwrap();
}

fn emit_trait_methods(out: &mut String, ctx: &Context<'_>, interface: &Interface) {
    let traits = &interface.uniffi_trait_methods;

    if let Some(method) = &traits.display_fmt {
        writeln!(out, "    # `Display` trait implementation.").unwrap();
        writeln!(out, "    def to_s(io : IO) : Nil").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some("clone_handle.value"),
            "      ",
        );
        writeln!(out, "      io << FfiConverterString.lift(result)").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &traits.debug_fmt {
        writeln!(out, "    # `Debug` trait implementation.").unwrap();
        writeln!(out, "    def inspect(io : IO) : Nil").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some("clone_handle.value"),
            "      ",
        );
        writeln!(out, "      io << FfiConverterString.lift(result)").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }

    if let Some(method) = &traits.eq_eq {
        writeln!(out, "    # `Eq` trait implementation.").unwrap();
        writeln!(out, "    def ==(other : self) : Bool").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some("clone_handle.value"),
            "      ",
        );
        writeln!(out, "      FfiConverterBoolean.lift(result)").unwrap();
        writeln!(out, "    end").unwrap();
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
        writeln!(out, "    # `Ord` trait implementation.").unwrap();
        writeln!(out, "    def <=>(other : self) : Int32").unwrap();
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

    if let Some(method) = &traits.hash_hash {
        writeln!(out, "    # `Hash` trait implementation.").unwrap();
        writeln!(out, "    def hash(hasher)").unwrap();
        emit_call(
            out,
            ctx,
            &method.callable,
            Some("clone_handle.value"),
            "      ",
        );
        writeln!(out, "      FfiConverterUInt64.lift(result).hash(hasher)").unwrap();
        writeln!(out, "    end").unwrap();
        writeln!(out).unwrap();
    }
}

fn emit_object_converter(out: &mut String, ctx: &Context<'_>, interface: &Interface, name: &str) {
    let canonical = &interface.self_type.canonical_name;
    if ctx.converter_emitted(canonical) {
        return;
    }
    writeln!(out, "  module FfiConverter{canonical}").unwrap();
    writeln!(out, "    extend self").unwrap();
    writeln!(
        out,
        "    # Adopt the Rust reference encoded in `handle`.\n    def lift(handle : UInt64) : {name}\n      {name}.wrap(UniFFI::Handle.new(handle))\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    # Transfer a reference to Rust: clone, then hand over the clone.\n    def lower(value : {name}) : UInt64\n      value.clone_handle.value\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    def read(io : IO) : {name}\n      {name}.wrap(UniFFI::Handle.new(io.read_bytes(UInt64, IO::ByteFormat::BigEndian)))\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    def write(io : IO, value : {name}) : Nil\n      io.write_bytes(value.clone_handle.value, IO::ByteFormat::BigEndian)\n    end"
    )
    .unwrap();
    writeln!(
        out,
        "    def allocation_size(value : {name}) : Int32\n      8\n    end"
    )
    .unwrap();
    if interface.self_type.is_used_as_error {
        writeln!(
            out,
            "    # Rust serializes object errors as a handle inside a RustBuffer.\n    def lift_exception(buf : UniFFI::RustBuffer) : Exception\n      lift(Ffi.lift(buf) {{ |io| io.read_bytes(UInt64, IO::ByteFormat::BigEndian) }})\n    end"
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
