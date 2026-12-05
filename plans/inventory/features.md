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
| Timestamp | i64 seconds + u32 nanos, buffer; pre-epoch uses sign + positive fraction | same | done | types, time |
| Duration | u64 seconds + u32 nanos, buffer | same | done | types, time |
| Option | i8 tag 0/1, buffer | same | done | types |
| Sequence | i32 count, buffer | same | done | types |
| Map | i32 count, alternating key/value | same | done | types |
| Set | i32 count | same | done | types |
| Box | same wire shape as inner | `general/types.rs` | done | types |
| Records | fields in declaration order, buffer | `general/records.rs` | done (value semantics) | types |
| Flat enums | i32 1-indexed discriminant, buffer | `uniffi_macros/src/enum_.rs` | done | types |
| Data-carrying enums | i32 tag + variant fields | same | done | types |
| Error enums | i32 tag + fields, `RustCallStatus.code == 1` | same | done | arithmetic, coverall |
| Object/trait errors | u64 handle serialized into the error buffer | `LowerError` / `lower_into_rust_buffer` | done (objects, traits, custom) | error-objects, error-types |
| Flat errors | message string on lift, tag-only on lower | `uniffi_macros/src/error.rs` | done | coverall |
| Panic propagation | `code == 2`, UTF-8 payload | `Helpers.*` | done | arithmetic |
| Contract version | `ffi_<ns>_uniffi_contract_version` | `general/checksums.rs` | done | implicit |
| API checksums | `uniffi_<ns>_checksum_*` | same | done | implicit |
| Objects `Arc<T>` | opaque u64 handle, clone/free | `general/objects.rs` | done | objects |
| Constructors / methods | handle arg first, clone per call | same | done | objects |
| Display/Debug/Eq/Hash/Ord traits | `uniffi_trait_methods` | `general/uniffi_traits.rs` | done for objects, records, enums, errors | trait-methods |
| Callback interfaces | vtable struct + handle map | `general/callback_interfaces.rs` | done | callbacks |
| Foreign traits | `with_foreign` interfaces | same | done | callbacks |
| Async functions | RustFuture poll/complete/free | `general/rust_future.rs` | done (free fns + methods) | futures |
| Async callbacks | ForeignFuture contract | `general/ffi_async_data.rs` | done (incl. cancellation) | async-callbacks |
| Custom types | builtin + into/from custom | `general/records.rs` | done (incl. custom error types, per-namespace config, `imports`, remote types) | custom, error-types, ext-types |
| External types | converter from another namespace | `general/type_definitions_from_api.rs` | done (records, objects, enums, traits, custom types) | ext-two, ext-types |
| Docstrings | rendered as Crystal comments | `general/nodes.rs` | done (all node kinds) | docstring |
| Default values | literals + `Default(T)` | `general/default.rs` | done (records, arguments, enum variant fields; named-only fallback) | udl, struct-default-values, enum-types |
| UDL interfaces | metadata embedded from `.udl` | `uniffi_udl` | done | udl |

## Fixtures

| Fixture | Source | Needs | State |
| --- | --- | --- | --- |
| arithmetic | `examples/arithmetic` (proc-macro port) | functions, errors, strings, bytes | green |
| coverall | `fixtures/coverall` (upstream) | records, enums, objects, traits, errors | green |
| objects | `fixtures/objects` | objects, Arc args/returns, traits, GC | green |
| types | `fixtures/types` | records, enums, compounds, timestamp/duration | green |
| callbacks | `fixtures/callbacks` | callback interfaces, error propagation | green |
| futures | `fixtures/futures` | async fns, cross-thread wakeup, concurrent fibers | green |
| custom | `fixtures/custom` | custom newtypes + `[bindings.crystal.custom_types]` | green |
| udl | `fixtures/udl` | `.udl` mode, defaults, UDL errors/enums/records | green |
| ext-two | `fixtures/ext-two` | records, objects, enums and traits defined in `ext-one` used across namespaces | green |
| async-callbacks | `fixtures/async-callbacks` | async foreign trait methods, errors, cancellation | green |
| time | `fixtures/time` (upstream) | pre-epoch timestamps, duration diff/overflow | green |
| error-objects | `fixtures/error-objects` | `Result<_, Arc<Object>>` and `Result<_, Object>` errors | green |
| error-types | `fixtures/error-types` (upstream) | object, trait, async, proc-macro and custom errors | green |
| trait-methods | `fixtures/trait-methods` (upstream) | Debug/Display/Eq/Hash/Ord on objects, records, enums, errors | green |
| keywords | `fixtures/keywords` (upstream) | keyword escaping in every position | green |
| enum-types | `fixtures/enum-types` (upstream) | explicit/negative/large discriminants, object/record/boxed variants, Eq objects | green |
| type-limits | `fixtures/type-limits` (upstream) | numeric bounds, NaN/inf, strings, bytes | green |
| large-enum | `fixtures/large-enum` (upstream) | recursive enum with ~100 variants, builtin name shadowing | green |
| struct-default-values | `fixtures/struct-default-values` (upstream) | non-trailing record defaults | green |
| mutable-records | `fixtures/mutable-records` (upstream) | immutable default + `mutable_records` config | green |
| docstring | `fixtures/docstring` (upstream) | docstrings on every node kind | green |
| ext-types | `fixtures/ext-types/{uniffi-one,custom-types,lib}` (upstream subset) | UDL+proc-macro mix, external records/enums/interfaces/traits, external and remote custom types (`Guid`, `Handle`, `Url`), per-namespace config | green |
