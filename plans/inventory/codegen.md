# Generated-code contract and Crystal constraints

## Files

| File | Owner | Contents |
| --- | --- | --- |
| `uniffi_runtime.cr` | `runtime/uniffi_runtime.cr` (verbatim) | `RustBuffer`, `ForeignBytes`, `RustCallStatus`, status constants, error classes, `panic_message` |
| `lib_<ns>.cr` | `gen_crystal/lib_file.rs` | `@[Link]` + `lib` block: aliases, vtable structs, every `ffi_definitions` function |
| `<ns>.cr` | `gen_crystal/namespace_file.rs` | contract/checksum checks, `Ffi` module, converters, type declarations, function wrappers |

`lib_<ns>.cr` and `<ns>.cr` require `./uniffi_runtime` relatively, so an output
directory is a self-contained Crystal source tree.

## Naming

- Namespace `my_crate` → module `MyCrate`, files `lib_my_crate.cr` / `my_crate.cr`.
- `[bindings.crystal] module_name` renames the module (and `lib` constant) but
  not the files; file names stay namespace-derived, matching upstream's
  separate `file_name` option (which this generator does not implement yet).
- `[bindings.crystal] cdylib_name` replaces the `@[Link(...)]` name.
- `omit_checksums = true` skips both the `check_api_checksums` definition and
  its call, leaving only the contract-version check.
- `--crate <name>` matches the Rust crate name or namespace name (dashes are
  normalized to underscores) and errors with the available names when nothing
  matches.
- External types are qualified by their *owning* namespace
  (`UniffiOneNs::UniffiOneType`, `ExtTypesCustom::FfiConverterTypeGuid`), and
  the namespace file requires `./<owner>`. A UDL namespace may differ from the
  crate name; the IR carries the namespace name, so requires stay correct.
- Custom-type config is looked up in the namespace that defines the type, not
  the consumer. That keeps an external custom type's Crystal name
  (`Guid`, `URI`, `Handle`) consistent across crates.
- `[bindings.crystal.custom_types.<Name>] imports = ["uri"]` emits
  `require "uri"` in every namespace file that declares or uses the type.
- Converter for canonical name `X` → `FfiConverterX` in the owning namespace.
- User type names → `UpperCamelCase`; fields/methods → `snake_case`; keywords get
  a trailing `_`.
- `lib` constant → `Lib<ModuleName>`; ABI structs are referenced as
  `Lib<ModuleName>::<Name>`.
- If a generated type has the same name as the namespace module
  (`trait_methods` + `TraitMethods`), the module is suffixed with `Bindings`
  (`TraitMethodsBindings`) because Crystal cannot nest a constant with the
  module's own name.
- Exported `Debug`/`Display`/`Eq`/`Hash`/`Ord` are implemented by calling the
  Rust trait methods; field-derived equality/hashing is only used when the
  trait is not exported.

## Call shape

```crystal
def self.add(a : UInt64, b : UInt64) : UInt64
  uniffi_arg_0 = FfiConverterUInt64.lower(a)
  uniffi_arg_1 = FfiConverterUInt64.lower(b)
  result = Ffi.rust_call do |status|
    LibUniffiArithmetic.uniffi_uniffi_arithmetic_fn_func_add(uniffi_arg_0, uniffi_arg_1, status)
  end
  FfiConverterUInt64.lift(result)
end
```

Lowered arguments are always assigned before the `lib` call. This is not style:
Crystal 1.22.3 crashes in LLVM codegen when a struct-returning call is used
directly as a `lib` argument.

Throwing callables use `Ffi.rust_call_with_error(lifter)`; the lifter is a
`Proc(UniFFI::RustBuffer, Exception)` that consumes (and frees) the error
buffer.

## Wire format cheatsheet

| Type | Encoding |
| --- | --- |
| integers/floats | fixed width, big endian |
| `bool` | `i8` `0`/`1` (FFI) / one byte (wire) |
| `String` | FFI: raw UTF-8 `RustBuffer`; wire: `i32` length + bytes |
| `Bytes` | wire: `i32` length + bytes |
| `Option<T>` | `i8` tag, then value when `1` |
| `Vec`/`HashMap`/`HashSet` | `i32` count + elements |
| `Timestamp` | `i64` seconds + `u32` nanos; pre-epoch is `sign * whole_seconds` plus a positive fractional part (`UNIX_EPOCH - Duration`), not a floor/`1e9 - nanos` pair |
| `Duration` | `u64` seconds + `u32` nanos |
| enum/error | `i32` variant tag, **1-indexed**, then fields |
| record | fields in declaration order |
| object | opaque `u64` handle |

Enum tags are the variant position, not the Rust `repr` discriminant; this
matches `uniffi_macros/src/enum_.rs` (`put_i32(idx)` with `idx = i + 1`).

## Performance notes

- Lowering a composed buffered type (records, enums, options, sequences, sets,
  maps, custom types, object/trait handles) computes the exact wire size with
  `allocation_size(value)`, allocates through `rustbuffer_alloc`, and writes
  into the buffer in place with `Ffi.lower_sized`. This removes the intermediate
  `IO::Memory` and its copy; the old path stays as a fallback for namespaces
  without `rustbuffer_alloc` and for top-level strings, which already lower
  with a single `rustbuffer_from_bytes` copy.
- Lifting wraps the Rust slice in an `IO::Memory`; no copy, and the buffer is
  freed in `ensure`.
- Strings are read with `IO#read_string` (single allocation); byte sequences
  allocate a `Bytes` of the exact length.
- `Array(T).new(length)` uses the capacity overload, then pushes; maps/sets
  grow as needed.
- `benchmarks/converters.cr` tracks the end-to-end call path.

Measured with `crystal run --release` on macOS (best of 9 trials, local machine;
end-to-end numbers include the FFI call so they move less than the isolated
lowering numbers):

| Operation | Before | After | Change |
| --- | --- | --- | --- |
| lower `Bytes` 4 KiB | ~0.32M/s | ~1.7-3.3M/s | 5-10x |
| lower `Bytes` 16 B | ~2.9M/s | ~3.7M/s | +28% |
| lower rich enum (`Pair("a", 2)`) | ~2.5M/s | ~3.4-4.2M/s | +40-70% |
| flat enum call (end to end) | ~1.10M/s | ~1.27M/s | +15% |
| large record round-trip (end to end) | ~37k/s | ~37k/s | unchanged |
| top-level string round-trip (end to end) | ~1.5M/s | ~1.5M/s | unchanged |

The large Bytes win comes from avoiding `IO::Memory` growth: a 4 KiB write used
to reallocate and copy repeatedly before landing in Rust memory.

## Known compiler constraints

- Crystal namespaced method calls use `.`, e.g. `UniFFI.panic_message(buf)`;
  `UniFFI::panic_message` is a constant lookup and does not parse.
- `@[Extern]` is required for structs used in `lib` declarations.
- Defaulted parameters must be trailing.
- Enum variant classes nest inside the enum class. A variant whose name equals
  a field type (`For::Return` with a `Return` field) shadows that type, so
  variant field types are qualified with the namespace module when shadowed.
  Built-in names are qualified with `::` (`LargeEnum::Value::String` with a
  `String` field emits `::String`); the same applies to `Bool` in generated
  `==` signatures.
- `Time::Span` uses `total_nanoseconds` to avoid float precision loss when
  serializing. This limits durations to `i64` nanoseconds (~292 years), while
  Rust `Duration` is `u64` seconds; out-of-range durations are not representable.

## Async foreign futures

Async callback/trait methods use Rust's `ForeignFuture` contract: the vtable
method receives `uniffi_future_callback`, `uniffi_callback_data` and a
`*mut ForeignFutureDroppedCallbackStruct` out-parameter, and the foreign side
completes later with a `ForeignFutureResult<T>` struct.

See `docs/crystal_c_bindings.md` for the general Crystal/C interop notes this
section is distilled from.

Crystal represents C function pointers as `Proc` types. A `Proc` is *two*
words (`{fn_ptr, closure_data}`); a C function pointer is one. Crystal expands
and shrinks `Proc` values at direct C ABI interchanges (lib calls, struct field
assignment), but a **`Proc`-typed parameter inside a C callback signature is
one word in the callee while the same type is two words when passed to a
regular Crystal method**. Forwarding such a parameter to a method therefore
produces an LLVM verification failure:

```
Module validation failed: Call parameter type does not match function signature!
  ptr %uniffi_future_callback
  %"->" = type { ptr, ptr }
```

(`crystal-lang/crystal#9249` has the same ICE message for an unrelated
nilable-narrowing bug; the shape here is the `Proc` duality described in
`Proc`'s docs and on the forum: "`Proc` vs. function pointer"
<https://forum.crystal-lang.org/t/proc-vs-function-pointer/9121>, posts 1-2
and 11, where a C function pointer taking another C function pointer is
affected.)

The generator never lets a `Proc` cross that boundary:

1. `pipeline::ffi::ffi_type_name` lowers `FfiType::Function` names starting with
   `ForeignFutureComplete` to `Void*`. Logically identical ABI, no `Proc`
   value involved.
2. The vtable proc forwards the `Void*` to a normal module method, which roots
   `{completer, callback_data}` in `UniFFI::ForeignFutures` and spawns a fiber.
3. The fiber reconstructs the callback locally with
   `Proc(UInt64, Result, Nil).new(state.completer, Pointer(Void).null)` and
   invokes it only if the registry still holds the state. This is the same
   pattern Crystal's own stdlib uses for C-provided function pointers
   (`src/xml.cr:201`, `src/crystal/system/win32/iocp.cr:25`).
4. `ForeignFutureDroppedCallback` calls `ForeignFutures#cancel(handle)`, which
   unroots the state; the fiber's `take` then returns nil and the result is
   discarded.

This is also the forum-endorsed workaround for lib structs whose function
pointers take other function pointers (thread 9121, post 11), and it matches
the `Box.box` guidance in `Proc`'s documentation for C callbacks with user
data.

Tradeoff: `Void*` gives up the compiler's signature checking for that one
parameter (asterite's objection in
<https://forum.crystal-lang.org/t/passing-crystal-callbacks-to-c-structs-with-safe-user-interfaces/499>).
It is acceptable here only because the pointer never escapes
`ForeignFutures`, is immediately rebuilt as a typed `Proc` with
`Proc(..., Nil).new(ptr, nil)`, and is only ever invoked with the exact
`ForeignFutureResult<T>` struct matching that vtable method. A future `CProc`
type would remove the tradeoff entirely.
