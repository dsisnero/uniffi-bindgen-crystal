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
- Converter for canonical name `X` → `FfiConverterX` in the owning namespace.
- User type names → `UpperCamelCase`; fields/methods → `snake_case`; keywords get
  a trailing `_`.
- `lib` constant → `Lib<ModuleName>`; ABI structs are referenced as
  `Lib<ModuleName>::<Name>`.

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
| `Timestamp` | `i64` seconds + `u32` nanos |
| `Duration` | `u64` seconds + `u32` nanos |
| enum/error | `i32` variant tag, **1-indexed**, then fields |
| record | fields in declaration order |
| object | opaque `u64` handle |

Enum tags are the variant position, not the Rust `repr` discriminant; this
matches `uniffi_macros/src/enum_.rs` (`put_i32(idx)` with `idx = i + 1`).

## Known compiler constraints

- Crystal namespaced method calls use `.`, e.g. `UniFFI.panic_message(buf)`;
  `UniFFI::panic_message` is a constant lookup and does not parse.
- `@[Extern]` is required for structs used in `lib` declarations.
- Defaulted parameters must be trailing.
- `Time::Span` uses `total_nanoseconds` to avoid float precision loss when
  serializing.
