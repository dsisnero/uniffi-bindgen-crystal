# uniffi-bindgen-crystal

[![CI](https://github.com/dsisnero/uniffi-bindgen-crystal/actions/workflows/ci.yml/badge.svg)](https://github.com/dsisnero/uniffi-bindgen-crystal/actions/workflows/ci.yml)

Generate idiomatic Crystal bindings for Rust libraries that expose a
[UniFFI](https://mozilla.github.io/uniffi-rs/) interface.

- The generator is a Rust binary in `bindgen/`, built on `uniffi_bindgen`'s
  bindings IR pipeline (uniffi 0.33).
- `runtime/uniffi_runtime.cr` is the shared Crystal runtime emitted into every
  output directory.
- `spec/` verifies generated code against real Rust fixtures.

## Status

Supported: primitives, strings, bytes, records, enums, errors (rich, flat and
object errors),
objects (`Arc<T>`), callback interfaces, trait interfaces, async functions and
async foreign calls,
custom types (local, external and remote), UDL and proc-macro interfaces,
external types across namespaces, defaults and contract/checksum verification.
The upstream `coverall` and `ext-types` fixtures run end to end.
See `plans/parity.md` for the live status and `plans/inventory/` for details.

## Install

### CLI

```bash
cargo install --path bindgen --locked
```

or build it from a checkout:

```bash
cargo build --release -p uniffi-bindgen-crystal
target/release/uniffi-bindgen-crystal --help
```

### Runtime shard

Generated directories are self-contained by default: they include
`uniffi_runtime.cr`. To share one runtime between several generated crates,
set `standalone = false` in the generating crate's `uniffi.toml`:

```toml
[bindings.crystal]
standalone = false
```

Generated files then emit `require "uniffi-bindgen-crystal"` instead of a
relative runtime require, so add the shard to the consuming application:

```yaml
dependencies:
  uniffi-bindgen-crystal:
    github: dsisnero/uniffi-bindgen-crystal
```

## Usage

```bash
cargo build -p uniffi-fixture-arithmetic

# Both the positional form and the upstream-style flags work:
cargo run -p uniffi-bindgen-crystal -- generate \
  --library target/debug/libuniffi_arithmetic.dylib \
  --out-dir out/

CRYSTAL_LIBRARY_PATH=target/debug crystal run out/try.cr
```

`--config` reads `[bindings.crystal]` overrides (or upstream's global config
format); a crate-level `uniffi.toml` next to the Rust crate is discovered
automatically.

Each output directory is self-contained by default (see
[Install → Runtime shard](#runtime-shard) for `standalone = false`).

`--crate <name>` limits generation to one crate in the library, and
`--config uniffi.toml` reads `[bindings.crystal]` settings.

Generated files:

- `uniffi_runtime.cr` – shared ABI structs, call status constants and errors.
- `lib_<namespace>.cr` – `lib` declarations for every Rust FFI symbol.
- `<namespace>.cr` – public API, `FfiConverter` modules and call helpers.

## Benchmarks

Converter micro-benchmarks (run after `scripts/generate.sh`):

```bash
CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal run --release benchmarks/converters.cr
```

Typical local numbers (Apple silicon, release build): numeric call ~12.5M
ops/s, string round-trip ~1.5M ops/s, rich enum ~600K ops/s, flat enum call
~1.25M ops/s, object method ~1.3M ops/s, large mixed record ~37K ops/s. Composed
buffered types lower directly into Rust memory; see
`plans/inventory/codegen.md` for before/after measurements.

## Documentation

- [`docs/crystal_c_bindings.md`](docs/crystal_c_bindings.md) — Crystal ↔ C
  callbacks, `Proc` vs function pointers, `Box.box`, `Void*` workarounds, and
  the foreign-future implementation notes.
- [`plans/parity.md`](plans/parity.md) — feature status and next steps.

## Development

```bash
scripts/generate.sh          # build fixtures + regenerate spec/generated
scripts/check.sh             # cargo fmt/test/clippy + crystal format/spec

CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec
```

## Contributors

- [Dominic Sisneros](https://github.com/dsisnero) - creator and maintainer
