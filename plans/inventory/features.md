# Feature inventory

Upstream references use uniffi 0.33 paths. `general` = `uniffi_bindgen/src/pipeline/general`.
Go/C#/Zig generators target 0.31/0.32 and use `ComponentInterface`; their
`templates/` are used as behavioral references, not ported verbatim.

| Feature | Wire/ABI rule | Upstream reference | Crystal state | Spec |
| --- | --- | --- | --- | --- |
| Free functions | scaffolding fn, `RustCallStatus*` last | `general/ffi_functions.rs` | done | arithmetic |
| Primitives | direct C ABI values | `uniffi_core/src/ffi_converter_impls.rs` | done | arithmetic |
| Boolean | lowered as `Int8` | same | done | arithmetic |
| String | owned `RustBuffer`, raw UTF-8 (no prefix) | same | done | arithmetic |
| Bytes | `RustBuffer`, i32 length prefix + raw bytes | same | done | arithmetic |
| Timestamp | i64 seconds + u32 nanos, buffer | same | done | none yet |
| Duration | u64 seconds + u32 nanos, buffer | same | done | none yet |
| Option | i8 tag 0/1, buffer | same | done | none yet |
| Sequence | i32 count, buffer | same | done | none yet |
| Map | i32 count, alternating key/value | same | done | none yet |
| Set | i32 count | same | done | none yet |
| Box | same wire shape as inner | `general/types.rs` | done | none yet |
| Records | fields in declaration order, buffer | `general/records.rs` | done | none yet |
| Flat enums | i32 1-indexed discriminant, buffer | `uniffi_macros/src/enum_.rs` | done | none yet |
| Data-carrying enums | i32 tag + variant fields | same | done | arithmetic (error) |
| Error enums | i32 tag + fields, `RustCallStatus.code == 1` | same | done | arithmetic |
| Panic propagation | `code == 2`, UTF-8 payload | `Helpers.*` | done | arithmetic |
| Contract version | `ffi_<ns>_uniffi_contract_version` | `general/checksums.rs` | done | implicit |
| API checksums | `uniffi_<ns>_checksum_*` | same | done | implicit |
| Objects `Arc<T>` | opaque u64 handle, clone/free | `general/objects.rs` | done | objects |
| Constructors / methods | handle arg first, clone per call | same | done | objects |
| Display/Debug/Eq/Hash traits | `uniffi_trait_methods` | `general/uniffi_traits.rs` | Display/Debug done | objects |
| Callback interfaces | vtable struct + handle map | `general/callback_interfaces.rs` | todo | – |
| Foreign traits | `with_foreign` interfaces | same | todo | – |
| Async functions | RustFuture poll/complete/free | `general/rust_future.rs` | todo | – |
| Custom types | builtin + into/from custom | `general/records.rs` | todo | – |
| External types | converter from another namespace | `general/type_definitions_from_api.rs` | partial (naming) | none yet |
| Docstrings | rendered as Crystal comments | `general/nodes.rs` | done for types | – |
| Default values | literals + `Default(T)` | `general/default.rs` | partial (trailing) | none yet |

## Fixtures

| Fixture | Source | Needs | State |
| --- | --- | --- | --- |
| arithmetic | `examples/arithmetic` (proc-macro port) | functions, errors, strings, bytes | green |
| coverall | `fixtures/coverall` | records, enums, objects, timestamps | todo (objects now supported) |
| objects | `fixtures/objects` | objects, Arc args/returns, traits, GC | green |
| callbacks | `fixtures/callbacks` | callback interfaces | todo |
| futures | `examples/futures` | async | todo |
| traits | `examples/traits` | foreign traits | todo |
| error-types | `fixtures/error-types` | flat/rich errors, defaults | todo |
