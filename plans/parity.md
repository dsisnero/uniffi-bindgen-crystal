# Parity status

Live status for the Crystal bindings generator. Upstream source of truth:
`mozilla/uniffi-rs` @ `0.33.0` (`aba8ff34`).

## Where we are

**Focus:** the upstream `coverall` fixture is green end to end.

- Generator: `bindgen/` (Rust, `uniffi_bindgen` 0.33 + `general` pipeline).
- Supported: free functions, primitive/`String`/`Bytes` arguments and returns,
  `Timestamp`/`Duration`, `Option`/`Sequence`/`Map`/`Set`/`Box` converters,
  records, flat and data-carrying enums, error enums, contract version and
  API checksum verification, panic → `UniFFI::InternalError`. Records and enum
  variants have Crystal value semantics (`==`, `hash`).
- Objects: constructors (primary + named), instance methods, `Arc<T>` arguments
  and returns, handle clone-per-call, `close`/`finalize` (GC) release,
  `Display`/`Debug`/`Eq`/`Hash` trait methods.
- Callbacks: foreign `module` interfaces, handle maps with clone/free
  refcounting, vtable registration at load, expected errors serialized back to
  Rust (`code = 1`), unexpected exceptions sent as a UTF-8 message (`code = 2`).
- Async: Rust futures driven from Crystal fibers via typed poll/complete/free
  FFI pairs, a pipe-based wakeup for continuations invoked on Rust threads, and
  error propagation through `RustCallStatus`.
- Trait interfaces: Rust implementations exposed as `...Ref` classes that
  implement the generated module, Crystal implementations passed to Rust
  through the same vtable machinery as callbacks (both directions tested).
- Exported trait methods: records, enums, objects and errors call Rust for
  `Debug`/`Display`/`Eq`/`Hash`/`Ord` (upstream `trait-methods` fixture, whose
  equality/order deliberately ignores fields). Crystal `Comparable` is included
  when `Ord` is exported. A namespace whose module name collides with a
  generated type is suffixed with `Bindings` (`TraitMethodsBindings`).
- Error object types (`Result<_, Arc<Object>>`, trait objects, custom error
  types) are raised as Crystal `Exception` subclasses that keep their Rust
  methods; the upstream `error-types` fixture covers wrapped/unwrapped object
  errors, trait-object errors, async errors, proc-macro object errors and
  enum/tuple/custom errors.
- Custom types: configured through `[bindings.crystal.custom_types]`
  (`type_name`, `into_custom`, `from_custom`), including nested in records and
  options; crate-level `uniffi.toml` is discovered through cargo metadata.
- UDL mode: `.udl` interfaces load through the library metadata; UDL defaults
  (including non-trailing ones via a named-only initializer) are applied.
- Flat errors: message-based on the wire (read consumes the message, lowering
  writes only the discriminant, matching Rust's lower-only semantics).
- Coverall (`fixtures/coverall`, upstream UDL + macros): dictionaries with
  object fields, data-carrying enums, flat/rich errors, `Arc<Self>` methods,
  fallible constructors, trait objects in both directions.
- Performance: buffered types serialize into an `IO::Memory` and then copy once
  into a Rust buffer; lifts are zero-copy (`IO::Memory` over the Rust slice).
  String reads allocate once via `IO#read_string`. `benchmarks/converters.cr`
  records the baseline.
- Mutability: records are immutable by default (`getter`) and opt into setters
  through `[bindings.crystal] mutable_records`, matching upstream; validated by
  the upstream `mutable-records` fixture.
- Docstrings: rendered for namespaces, functions, records/fields, enums and
  variants, errors, objects, constructors, methods and callbacks (upstream
  `docstring` fixture, including `/*`/`*/` in text).
- Defaults: record fields, function arguments and enum variant fields apply
  UDL/proc-macro defaults; non-trailing defaults use a named-only initializer
  (validated by the upstream `struct-default-values` fixture).
- Shadowing: variant names can shadow both generated types and Crystal
  built-ins (`For::Return`, `Value::String`, `Value::Bool`); field types and
  `==` signatures are qualified accordingly. The upstream `large-enum` fixture
  (recursive `Value` enum with ~100 variants) compiles and constructs.
- Numeric bounds: the upstream `type-limits` fixture covers min/max for every
  integer width, NaN/infinity floats, empty/Unicode strings and arbitrary bytes.
- Enums: the upstream `enum-types` fixture (explicit/negative/large
  discriminants, object/record variants, `Box<T>` variants and arguments,
  defaulted variant fields, `Eq` on objects) generates and runs.
- Identifier escaping: the upstream `keywords` fixture (traits, records, enums,
  errors, custom types and arguments named after Crystal keywords) generates and
  runs; enum variant field types are namespace-qualified when a variant name
  would shadow them.
- Timestamps: pre-epoch values now match Rust's
  `UNIX_EPOCH - Duration` encoding (upstream `uniffi-fixture-time` port with 10
  specs, including negative timestamps).
- External types: records, objects, flat/rich enums and trait interfaces are
  qualified with the owning namespace's module, and generated files `require`
  the files they reference. Crystal implementations of an external trait are
  registered in that trait's owning namespace.
- Async foreign calls: `#[uniffi::export(with_foreign)]` trait methods with
  `async_trait`, completing Rust's `ForeignFuture` via a registry-rooted
  `Void*` completer (see `plans/inventory/codegen.md`).
- Gates: `scripts/check.sh` (cargo fmt/test/clippy, generate, crystal format,
  `crystal spec`).

**Next up:** optional optimization: compute serialized sizes and write directly
into Rust buffers instead of allocating an `IO::Memory` and copying
(`benchmarks/converters.cr` is the baseline).

Evidence: 145 specs across arithmetic (11), objects (11), types (12), callbacks
(8), futures (6), custom (4), UDL (6), coverall (16), external types (6), async
foreign calls (8), chronological (10), object errors (3), error types (9), trait
methods (7), keywords (6), enum types (7), type limits (4), large enum (2),
struct defaults (2), mutable records (2) and docstrings (5).

## Gates

| Gate | Command | State |
| --- | --- | --- |
| Rust format | `cargo fmt --all -- --check` | green |
| Rust tests | `cargo test --workspace` | green |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | green |
| Generate | `scripts/generate.sh` | green |
| Crystal format | `crystal tool format --check src spec` | green |
| Crystal specs | `CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec` | 145/145 green |

## Phase status

| Phase | Scope | State |
| --- | --- | --- |
| 1 | Scaffolding, IR pipeline, primitives, strings, bytes, errors | done |
| 2 | C ABI + runtime hardening, contract/checksum checks | done (folded into 1) |
| 3 | Records, enums, compounds, custom errors | done (types + custom fixtures) |
| 4 | Objects (`Arc<T>`), constructors, methods, GC lifecycle | done |
| 5 | Callback interfaces, foreign traits | done |
| 6 | Async functions / Rust futures | done (free fns, methods, foreign futures) |
| 7 | Full fixture suite, packaging, CI matrix | fixtures: 20; packaging: `standalone` option; CI: ubuntu+macos matrix |

## Inventory pointers

- `plans/inventory/features.md` – feature matrix with upstream references.
- `plans/plan.md` – original 7-phase design; see the "Reality check" header for
  divergences from 0.33 upstream.
- `plans/inventory/codegen.md` – generated-file contract and Crystal
  codegen constraints (compiler workaround, naming).

## Known divergences

- No Askama templates: rendering is procedural Rust. Rationale: the general IR
  types are foreign and would each need wrapper types for templates; procedural
  rendering keeps all naming/lifting logic unit-testable without a second layer.
- The CLI accepts both `generate <source> <out-dir>` and
  `generate --library <path> --out-dir <dir>`.
- `Config` supports `module_name`, `cdylib_name`, `omit_checksums`,
  `standalone` and `custom_types`; type/field renames are handled by the
  upstream IR (`[bindings.crystal.rename.<namespace>]`).
- Non-trailing UDL defaults are emitted as required parameters (Crystal
  argument ordering rule).
