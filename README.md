# uniffi-bindgen-crystal

Generate idiomatic Crystal bindings for Rust libraries that expose a
[UniFFI](https://mozilla.github.io/uniffi-rs/) interface.

- The generator is a Rust binary in `bindgen/`, built on `uniffi_bindgen`'s
  bindings IR pipeline (uniffi 0.33).
- `runtime/uniffi_runtime.cr` is the shared Crystal runtime emitted into every
  output directory.
- `spec/` verifies generated code against real Rust fixtures.

## Status

Phase 1 (primitives, strings, bytes, functions, errors, contract/checksum
verification) is supported end to end against `fixtures/arithmetic`.
See `plans/parity.md` for the live status.

## Usage

```bash
cargo build -p uniffi-fixture-arithmetic
cargo run -p uniffi-bindgen-crystal -- generate \
  target/debug/libuniffi_arithmetic.dylib \
  out/

CRYSTAL_LIBRARY_PATH=target/debug crystal run out/try.cr
```

`--crate <name>` limits generation to one crate in the library, and
`--config uniffi.toml` reads `[bindings.crystal]` settings.

Generated files:

- `uniffi_runtime.cr` – shared ABI structs, call status constants and errors.
- `lib_<namespace>.cr` – `lib` declarations for every Rust FFI symbol.
- `<namespace>.cr` – public API, `FfiConverter` modules and call helpers.

## Development

```bash
scripts/generate.sh          # build fixtures + regenerate spec/generated
scripts/check.sh             # cargo fmt/test/clippy + crystal format/spec
```

## Contributors

- [Dominic Sisneros](https://github.com/dsisnero) - creator and maintainer
