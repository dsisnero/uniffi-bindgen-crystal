# Changelog

All notable changes to this project are documented here.

Version tags use the form `vX.Y.Z+vA.B.C`, where `X.Y.Z` is the version of this
generator and `A.B.C` is the `uniffi-rs` version it targets.

## v0.1.0+v0.33.0 — unreleased

First release. Targets `uniffi-rs` 0.33.0
(`aba8ff347b15c3630a136ed56b3405e04ae8d129`) and Crystal 1.22.3+.

### Added

- Crystal bindings generator (`bindgen/`) built on uniffi 0.33's `general` IR
  pipeline. Renderers are procedural Rust instead of Askama templates.
- Type coverage: primitives, strings, bytes, timestamps (including pre-epoch
  values), durations, options, sequences, sets, maps, boxed values, records and
  enums (flat, data-carrying, error and non-exhaustive).
- Error support: rich enums, flat errors, object errors, trait-object errors and
  custom error types, mapped to Crystal exceptions.
- Objects (`Arc<T>`): constructors (named and fallible), methods, exported
  `Debug`/`Display`/`Eq`/`Hash`/`Ord` traits, and GC-driven `close`.
- Callback interfaces and trait interfaces in both directions, including async
  foreign calls with cancellation.
- UDL and proc-macro interfaces in the same binary, including a UDL namespace
  that differs from its crate name.
- External types across namespaces: records, enums, interfaces, traits and
  custom types, with qualified converters and a correct `require` graph.
- Custom types configured through `[bindings.crystal.custom_types]`, including
  external/remote custom types (`use_remote_type!`) and `imports` (for example
  `Url` mapped to Crystal's `URI`).
- Configuration: `module_name`, `cdylib_name`, `omit_checksums`, `standalone`,
  `mutable_records` and `custom_types` (see `docs/CONFIGURATION.md`).
- CLI: `generate` with positional `SOURCE`/`OUT_DIR` or upstream-style
  `--library`/`--out-dir`, plus `--crate`, `--config`, `--features`,
  `--all-features`, `--no-default-features`, `--metadata-no-deps` and
  `--target`; `inspect` dumps the general IR.
- Crystal runtime (`runtime/uniffi_runtime.cr`), emitted into each output
  directory or shared through the shard with `standalone = false`.
- Contract-version and API-checksum verification at load time.
- Fixtures: 25 crates / 25 namespaces, including upstream `coverall`,
  `error-types`, `ext-types`, `time`, `trait-methods`, `keywords`,
  `enum-types`, `type-limits`, `large-enum`, `struct-default-values`,
  `mutable-records` and `docstring`.
- CI gate on Ubuntu and macOS and a tag-driven release workflow.

### Fixed

- `omit_checksums = true` now omits the `check_api_checksums` definition as well
  as its call.
- `--crate` matches the Rust crate or namespace name and fails with the list of
  available crates instead of writing an empty directory.
- Invalid or unknown keys in `[bindings.crystal]` are reported as errors instead
  of silently resetting the configuration to defaults.
- Generating from a compiled library no longer requires a Cargo project in the
  current directory; `cargo metadata` is mandatory only for `src:` and `.udl`
  sources, so bindings can be regenerated from a language shard.
- Custom-type configuration is resolved from the namespace that defines the
  type, so external custom types keep their Crystal name and converter.
- Pre-epoch timestamps encode the negative whole-second part plus a positive
  fractional part, matching `uniffi_core`.
- Flat enums lower as a 1-indexed `i32`; flat errors lower tag-only.
- Enum variant defaults that are not trailing use a named-only initializer, and
  shadowed field types are qualified (for example `For::Return`, `::String`).
- Crystal 1.22 codegen crash avoided by assigning lowered arguments to locals
  before `lib` calls and by passing foreign-future completers as `Void*`.
- Enum variant flags are grouped in a struct, keeping clippy clean.

### Performance

- Composed buffered types lower directly into Rust memory:
  converters emit `allocation_size` and `Ffi.lower_sized` allocates through
  `rustbuffer_alloc` instead of building an `IO::Memory` and copying it.
  Isolated lowering is 40–70% faster for rich enums, 28% for 16-byte `Bytes`
  and 5–10x for 4 KiB `Bytes`; see `plans/inventory/codegen.md`.
- Strings and bytes read with a single allocation; top-level strings keep the
  one-copy `rustbuffer_from_bytes` path.
- Converter benchmarks live in `benchmarks/converters.cr`.

### Documentation

- `docs/crystal_c_bindings.md` documents the Crystal ↔ C interop issues
  (`Proc` vs function pointers, `Box.box`, the `Void*` workaround).
- `docs/CONFIGURATION.md`, `docs/RELEASE.md`, `CONTRIBUTING.md` and this
  changelog follow the sibling UniFFI generators.
- `plans/parity.md` tracks upstream parity and next steps.

### Tests

- 159 Crystal specs across 23 spec files, 14 Rust unit tests and 7 generation
  smoke tests (`bindgen/tests/config_smoke.rs`) covering module/link renaming,
  checksum omission, `--crate` filtering and in-place lowering.
