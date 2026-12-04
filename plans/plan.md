# Implementation Plan: `uniffi-bindgen-crystal`

An external, standalone Rust CLI tool and code generator that produces idiomatic, zero-overhead Crystal bindings from Rust libraries using Mozilla's `uniffi_bindgen` library mode—modeled after `uniffi-bindgen-zig`, `uniffi-bindgen-c`, and `uniffi-bindgen-kotlin`.

## Reality check (2026-12, uniffi 0.33.0)

The phases below were written against the pre-0.33 `BindingGenerator` API. Current
upstream (`aba8ff34`, 0.33.0) removed `BindingGenerator` and `library_mode`; this
implementation therefore:

- loads metadata with `BindgenLoader::load_metadata` /
  `load_pipeline_initial_root`,
- runs `uniffi_bindgen::pipeline::general::pipeline("crystal")` and consumes the
  general IR (which already resolves FFI function names, FFI definitions,
  checksums and the RustBuffer helpers),
- renders Crystal with procedural Rust renderers (`bindgen/src/gen_crystal/`)
  instead of Askama templates, and
- emits a single shared `runtime/uniffi_runtime.cr` instead of per-namespace
  ABI structs.

Live status, gates and the next step live in `plans/parity.md`; this file stays
as the architectural rationale. The `Crystal` mapping notes below are updated
where 0.33 differs from the original assumptions.

---

## Architecture Overview

### Pipeline Flow
1. **Rust Library Compilation:** A target Rust crate compiles into a dynamic library (`cdylib`: `.so`, `.dylib`, or `.dll`) with UniFFI metadata embedded via `#[uniffi::export]` proc-macros or `.udl` files.
2. **Metadata Extraction (`uniffi_bindgen`):** `uniffi-bindgen-crystal` invokes `uniffi_bindgen::library_mode::generate_bindings` with a custom `BindingGenerator` implementation to extract `ComponentInterface` AST nodes (functions, records, enums, errors, objects, callback interfaces, traits, async futures, and custom types).
3. **Code Generation (`askama`):** For each component, the generator renders:
   - `uniffi_runtime.cr`: Shared C-ABI primitives (`RustBuffer`, `ForeignBytes`, `RustCallStatus`), big-endian `IO::Memory` lifting/lowering helpers, GC-safe `Box` handle registries, and error checks.
   - `lib_<namespace>.cr`: Low-level Crystal `lib Lib<Namespace>` C-ABI bindings (`@[Link("...")]`, `fun` declarations, and vtable structs).
   - `<namespace>.cr`: Idiomatic Crystal wrapper layer (classes, `record` value types, `enum`s, tagged union `abstract struct`s, `Exception` subclasses, `module` interfaces, and fiber-compatible async wrappers).

### Target Repository Layout
```text
uniffi-bindgen-crystal/
├── Cargo.toml
├── src/
│   ├── main.rs                  # CLI entrypoint (clap + uniffi_bindgen::library_mode)
│   ├── gen_crystal/
│   │   ├── mod.rs               # CrystalBindingGenerator & BindingGenerator trait impl
│   │   ├── config.rs            # Optional uniffi.toml Crystal configuration (module names, link libs)
│   │   ├── filters.rs           # Askama template filters (Crystal casing, keywords, type names)
│   │   ├── types.rs             # Mapping uniffi_bindgen::interface::Type -> CrystalCodeType
│   │   └── compounds.rs         # Option, Vec, HashMap, HashSet, CustomType code generators
│   └── templates/
│       ├── uniffi_runtime.cr.j2 # Shared runtime helpers
│       ├── lib_c_abi.cr.j2      # Raw `lib Lib<Namespace>` C-ABI declarations
│       ├── namespace.cr.j2      # Top-level idiomatic Crystal module entrypoint
│       ├── function.cr.j2       # Top-level function wrappers
│       ├── record.cr.j2         # Crystal `record` + lift/lower serialization
│       ├── enum.cr.j2           # Flat `enum` & data-carrying `abstract struct` unions
│       ├── error.cr.j2          # `Exception` subclasses + error lifting
│       ├── object.cr.j2         # `Arc<T>` wrapper classes with `finalize` & `#close`
│       ├── callback.cr.j2       # Callback interface modules, C vtables, & handle tables
│       └── async.cr.j2          # Rust Future polling bridged to Crystal Fibers
├── fixtures/                    # Vendored/git-submodule UniFFI test crates + Crystal specs
│   ├── arithmetic/
│   ├── coverall/
│   ├── callbacks/
│   ├── futures/
│   └── traits/
└── scripts/
    └── run_fixtures.sh          # Builds Rust cdylibs, runs bindgen, and executes `crystal spec`
```

---

## Phase 1: Project Scaffolding & `uniffi_bindgen` Integration

**Goal:** Stand up the Rust CLI crate, parse `ComponentInterface` metadata from a compiled `cdylib`, and emit valid skeleton `.cr` files.

### Steps
1. **Initialize Cargo Crate:**
   - Create `uniffi-bindgen-crystal` with dependencies: `uniffi_bindgen` (pinned to the target `uniffi-rs` version), `askama`, `clap`, `anyhow`, `serde`, and `heck` (for `UpperCamelCase` / `snake_case` conversions).
2. **Implement CLI Argument Parsing (`src/main.rs`):**
   - Support `--library <path-to-cdylib>` (primary mode), `--out-dir <dir>`, `--config <uniffi.toml>`, and optional `--crate <crate_name>` filtering.
   - Delegate execution to `uniffi_bindgen::library_mode::generate_bindings`.
3. **Implement `BindingGenerator` Trait (`src/gen_crystal/mod.rs`):**
   - Implement `new_config` (parsing `[bindings.crystal]` from `uniffi.toml` for custom module names, `@[Link]` library names, and type overrides).
   - Implement `update_component_configs` and `write_bindings` to render `uniffi_runtime.cr`, `lib_<namespace>.cr`, and `<namespace>.cr` into `--out-dir`.
4. **Crystal Identifier & Keyword Sanitization (`src/gen_crystal/filters.rs`):**
   - Map Rust `snake_case` functions/fields to Crystal `snake_case` methods/properties.
   - Map Rust types/variants to Crystal `UpperCamelCase` constants.
   - Escape Crystal reserved keywords (`abstract`, `alias`, `begin`, `break`, `case`, `class`, `def`, `do`, `else`, `elsif`, `end`, `ensure`, `enum`, `extend`, `false`, `for`, `fun`, `if`, `in`, `include`, `instance_sizeof`, `is_a?`, `lib`, `macro`, `module`, `next`, `nil`, `nil?`, `of`, `out`, `pointerof`, `private`, `protected`, `require`, `rescue`, `responds_to?`, `return`, `select`, `self`, `sizeof`, `struct`, `super`, `then`, `true`, `type`, `typeof`, `uninitialized`, `union`, `unless`, `until`, `verbatim`, `when`, `while`, `with`, `yield`) by appending `_` when used as parameter or field names.
5. **Verification Milestone:**
   - Run `cargo run -- --library target/debug/libarithmetic.so --out-dir /tmp/out` and verify clean file generation.

---

## Phase 2: C-ABI Foundation, Primitives & `uniffi_runtime.cr`

**Goal:** Establish the low-level Crystal `lib` declarations, memory lifecycle, error status handling, and primitive/string/byte FFI calls.

### Steps
1. **Define Core C-ABI Structs (`templates/lib_c_abi.cr.j2`):**
   - Declare `@[Link("...")]` (configurable via `uniffi.toml` or inferred from the `cdylib` filename).
   - Define C structs matching UniFFI's ABI layout:
     ```crystal
     @[Extern]
     struct RustBuffer
       capacity : UInt64
       len : UInt64
       data : Pointer(UInt8)
     end

     @[Extern]
     struct ForeignBytes
       len : Int32
       data : Pointer(UInt8)
     end

     @[Extern]
     struct RustCallStatus
       code : Int8
       error_buf : RustBuffer
     end
     ```
   - Declare UniFFI scaffolding buffer functions (`ffi_<ns>_rustbuffer_alloc`, `ffi_<ns>_rustbuffer_from_bytes`, `ffi_<ns>_rustbuffer_free`, `ffi_<ns>_rustbuffer_reserve`) and contract version check (`uniffi_<ns>_checksum_*` and `ffi_<ns>_uniffi_contract_version`).
2. **Implement Startup Contract & Checksum Verification:**
   - Emit an initialization check when `<namespace>.cr` loads that verifies `ffi_<ns>_uniffi_contract_version` and every function/method/constructor checksum against the compiled binary, raising a clear `UniFFI::ContractMismatchError` on drift.
3. **Implement `RustCallStatus` Checking (`templates/uniffi_runtime.cr.j2`):**
   - Wrap every FFI call in `UniFFI.rust_call` / `UniFFI.rust_call_with_error(error_lifter)`:
     - `code == 0` (`CALL_SUCCESS`): Return value.
     - `code == 1` (`CALL_ERROR`): Lift `error_buf` using the function's specific `Error` converter, free `error_buf`, and `raise` the Crystal exception.
     - `code == 2` (`CALL_UNEXPECTED_ERROR`): Lift UTF-8 panic message from `error_buf`, free `error_buf`, and `raise UniFFI::InternalError.new(msg)`.
4. **Implement Primitive, `String`, and `Bytes` Converters:**
   - Map `Int8..Int64`, `UInt8..UInt64`, `Float32`, `Float64`, `Bool` (`Int8` `0`/`1` over C-ABI) to native Crystal types.
   - Implement `FfiConverterString`:
     - **Lower:** Copy UTF-8 bytes (`str.to_slice`) into a newly allocated `RustBuffer` via `ffi_<ns>_rustbuffer_from_bytes`.
     - **Lift:** Construct `String.new(buf.data, buf.len)` and immediately free `buf` via `ffi_<ns>_rustbuffer_free`.
     - **Read/Write (in `IO::Memory`):** Big-endian `Int32` byte length prefix followed by raw UTF-8 bytes.
   - Implement `FfiConverterBytes` (`Slice(UInt8)` / `Bytes`): Big-endian `Int32` byte length prefix followed by raw bytes.
5. **Verification Milestone:**
   - Compile and pass Crystal specs for UniFFI's `arithmetic` fixture (top-level functions, primitive arithmetic, `String` round-trips, and panic propagation).

---

## Phase 3: Compound Types, Records, Enums & Custom Errors

**Goal:** Support UniFFI's big-endian binary serialization wire format (`IO::Memory`) for nested data structures and domain errors.

### Steps
1. **Build Big-Endian Wire Serialization Helpers (`uniffi_runtime.cr`):**
   - Standardize `read(io : IO)` and `write(value, io : IO)` methods on every `FfiConverter`:
     - Use `io.read_bytes(T, IO::ByteFormat::BigEndian)` and `io.write_bytes(val, IO::ByteFormat::BigEndian)` for all integer/float lengths, discriminants, and tags.
     - Implement `lift(buf : RustBuffer)` (wraps `IO::Memory.new(Slice.new(buf.data, buf.len))`, reads value, frees `buf` in `ensure`) and `lower(value) : RustBuffer` (writes to `IO::Memory`, copies slice into `RustBuffer`).
2. **Implement Compound Containers (`src/gen_crystal/compounds.rs`):**
   - `Optional<T>` -> `T?` (`T | Nil`): Write `0_i8` for `nil`, or `1_i8` followed by `T` serialization.
   - `Sequence<T>` -> `Array(T)`: Write `Int32` count (big-endian) followed by each element.
   - `Map<K, V>` -> `Hash(K, V)`: Write `Int32` count (big-endian) followed by alternating `K` and `V` payloads.
   - `Timestamp` / `Duration`: Map to Crystal's `Time` (`Int64` seconds + `UInt32` nanoseconds) and `Time::Span` (`UInt64` seconds + `UInt32` nanoseconds).
3. **Implement Records (`templates/record.cr.j2`):**
   - Generate idiomatic Crystal `record` value structs with default values where defined in UDL/proc-macros:
     ```crystal
     record Person,
       name : String,
       age : UInt32 = 0_u32
     ```
   - Generate corresponding `FfiConverterTypePerson` reading/writing fields in exact declaration order.
4. **Implement Flat Enums & Data-Carrying Tagged Unions (`templates/enum.cr.j2`):**
   - **Flat Enums** (no variant fields): Emit native Crystal `enum MyEnum` with `1`-indexed `Int32` wire discriminants.
   - **Rich / Tagged Enums** (variants with fields): Emit an `abstract struct` base type and nested `record` structs per variant, plus a type alias for exhaustive `case ... when` pattern matching:
     ```crystal
     abstract struct IpAddr
       record V4 < IpAddr, addr : String
       record V6 < IpAddr, addr : String
     end
     ```
   - Serialize/deserialize using a `1`-indexed `Int32` variant tag followed by the active variant's fields.
5. **Implement Custom Error Types (`templates/error.cr.j2`):**
   - Emit `class MyError < Exception` for flat errors, or a base `class MyError < Exception` with nested subclasses (`class MyError::NetworkTimeout < MyError`) for rich errors carrying fields.
   - Attach `FfiConverterTypeMyError` to `rust_call_with_error` so Rust `Err(MyError::...)` raises idiomatic Crystal exceptions.
6. **Verification Milestone:**
   - Pass Crystal specs covering nested records, optional collections, rich enums, and typed error raising/rescuing.

---

## Phase 4: Objects (`Arc<T>`), Constructors & Memory Lifecycle

**Goal:** Wrap stateful Rust `Object` interfaces (`Arc<T>`) as idiomatic Crystal classes with safe GC finalization and deterministic cleanup.

### Steps
1. **Pointer Handle Management (`templates/object.cr.j2`):**
   - Store the opaque `Pointer(Void)` returned by Rust constructors/methods inside an instance variable `@pointer : Pointer(Void)` and track closed state with `@closed = Atomic(Bool).new(false)`.
   - Implement `#close` (idempotent via `@closed.swap(true)`) to invoke `uniffi_<ns>_fn_free_<object>(@pointer, out status)` immediately.
   - Implement `def finalize` calling `#close` so Crystal's Boehm GC releases the underlying Rust `Arc<T>` if `#close` was not called manually.
2. **Constructors, Methods & Clone Semantics:**
   - Map Rust primary constructors (`new`) to `def initialize(...)` and named constructors (`#[uniffi::constructor]`) to class factory methods (`def self.from_file(...) : self`).
   - Before every method call on `@pointer`, clone the `Arc` pointer via `uniffi_<ns>_fn_clone_<object>(@pointer, out status)` (per UniFFI's thread-safe handle passing protocol) and guard against use-after-close (`raise UniFFI::ObjectClosedError.new if @closed.get`).
   - Support `Display` (`def to_s(io : IO)`), `Debug` (`def inspect(io : IO)`), `Eq` (`def ==(other)`), and `Hash` (`def hash(hasher)`) when exported by the Rust object (`uniffi_trait`).
3. **Verification Milestone:**
   - Pass UniFFI's `coverall` fixture specs, including multi-threaded/multi-fiber `Arc` cloning, cyclic/nested object references, and GC stress tests verifying zero leaks.

---

## Phase 5: Callback Interfaces & Foreign Traits

**Goal:** Allow Crystal classes to implement Rust `CallbackInterface` and `#[uniffi::export(with_foreign)]` traits safely across the C-ABI boundary.

### Steps
1. **Handle Table for Crystal Objects (`uniffi_runtime.cr`):**
   - Because Crystal C callbacks (`->(handle : UInt64, ...) { ... }`) cannot capture closures, implement a thread-safe `UniFFI::HandleMap(T)` backed by `Mutex` + `Hash(UInt64, T)` with a monotonic `Atomic(UInt64)` handle counter.
   - `insert(obj : T) : UInt64` retains a strong Crystal reference (preventing Boehm GC collection while Rust holds the handle) and returns the `UInt64` ID.
   - `get(handle : UInt64) : T` resolves the instance during callbacks; `remove(handle : UInt64)` deletes the entry when Rust invokes `uniffi_free`.
2. **Generate Crystal `module` & C VTable Struct (`templates/callback.cr.j2`):**
   - Emit a Crystal `module MyCallback` with `abstract def` methods matching the trait signature.
   - Generate a `@[Extern]` `struct UniffiVTableCallbackInterfaceMyCallback` containing non-capturing `Proc` pointers for `uniffi_free`, `uniffi_clone`, and every trait method.
   - Inside each vtable `Proc`:
     - Look up the Crystal object via `HANDLE_MAP.get(handle)`.
     - Lift arguments from `RustBuffer` / primitives.
     - Invoke the Crystal method inside a `begin ... rescue ex` block:
       - On success: write return value into `out_return : Pointer(...)` and set `out_status.code = 0_i8`.
       - On expected `Error` exception: lower error into `out_status.error_buf` and set `out_status.code = 1_i8`.
       - On unexpected exception: serialize `ex.message` into `out_status.error_buf` and set `out_status.code = 2_i8`.
3. **Register VTable on Startup:**
   - Call `uniffi_<ns>_fn_init_callback_vtable_<name>(pointerof(VTABLE))` once during module initialization.
4. **Verification Milestone:**
   - Pass UniFFI's `callbacks` and `traits` fixture suites (Crystal implementing Rust traits, throwing errors from Crystal callbacks back into Rust, and Rust dropping callback handles).

---

## Phase 6: Async Functions (`Future` <-> Crystal `Fiber`)

**Goal:** Bridge Rust `async fn` futures (polled on Tokio or arbitrary background threads) into synchronous-looking, non-blocking Crystal `Fiber` execution.

### Steps
1. **Thread-Safe Event Loop Wakeup Bridge (`uniffi_runtime.cr`):**
   - Crystal's scheduler and `Channel` primitives are not safe to signal directly from arbitrary OS threads created by Rust/Tokio.
   - Create a lightweight wakeup mechanism using a non-blocking `IO::FileDescriptor` pipe (`IO.pipe(read_blocking: false, write_blocking: false)`) or `eventfd` on Linux:
     - Store a `Channel(Nil)` per active Rust future inside a `HandleMap(Channel(Nil))`.
     - When Rust invokes the C continuation callback `->(data : UInt64, poll_result : Int8)` from any OS thread, push `data` into a lock-free/mutex-protected queue and write a single byte (`1_u8`) to the pipe's write FD (which is async-signal/thread-safe).
     - A dedicated background Crystal `Fiber` reads from the pipe's read FD (integrating cleanly with Crystal's `epoll`/`kqueue` event loop), pops the handle ID, and calls `channel.send(nil)`.
2. **Generate Future Polling Loop (`templates/async.cr.j2`):**
   - For every `async fn` or `async` object method:
     1. Call `future_handle = LibNs.uniffi_<ns>_fn_<func>(args...)`.
     2. Loop:
        - Allocate a single-use `channel = Channel(Nil).new(1)` and register `cb_handle = WAKEUP_MAP.insert(channel)`.
        - Call `LibNs.ffi_<ns>_rust_future_poll_<ret>(future_handle, CONTINUATION_PROC, cb_handle)`.
        - Wait on `channel.receive` (yielding the current Crystal `Fiber` without blocking the OS thread).
        - Break when `poll_result == 0_i8` (`RUST_FUTURE_POLL_READY`).
     3. Inside `ensure`:
        - Call `LibNs.ffi_<ns>_rust_future_complete_<ret>(future_handle, out status)`, check `status`, lift the result, and call `LibNs.ffi_<ns>_rust_future_free_<ret>(future_handle)` (ensuring cancellation/cleanup even if the Crystal fiber raises).
3. **Verification Milestone:**
   - Pass UniFFI's `futures` fixture suite, including concurrent Crystal fibers awaiting multiple Tokio futures simultaneously and error propagation from `async fn`.

---

## Phase 7: Fixture Test Suite, Packaging & Distribution

**Goal:** Achieve full parity with UniFFI's official conformance fixtures and package both the Rust generator and a companion Crystal helper shard.

### Steps
1. **Automate UniFFI Fixture Suite (`scripts/run_fixtures.sh`):**
   - Port/adapt tests from `mozilla/uniffi-rs/fixtures` (`arithmetic`, `coverall`, `callbacks`, `futures`, `traits`, `chronological`, `custom-types`, `docstring`) into `crystal spec` suites.
   - Run `crystal build --warnings all` and `crystal spec` in CI across Linux (`x86_64`, `aarch64`) and macOS (`arm64`, `x86_64`).
2. **Publish Companion Crystal Shard (`uniffi-crystal`):**
   - Optionally extract `uniffi_runtime.cr` into a versioned Crystal shard (`shard.yml`) so multi-crate Rust workspaces can share a single runtime without duplicate symbol collisions, while still supporting standalone single-file generation via a `--standalone` CLI flag.
3. **Document End-to-End Usage (`README.md`):**
   - Provide a complete walkthrough covering `Cargo.toml` (`crate-type = ["cdylib"]`), running `uniffi-bindgen-crystal`, configuring `uniffi.toml`, and compiling a Crystal app with `CRYSTAL_LIBRARY_PATH` / `@[Link]`.
