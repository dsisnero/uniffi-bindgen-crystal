# uniffi-bindgen-crystal

[![CI](https://github.com/dsisnero/uniffi-bindgen-crystal/actions/workflows/ci.yml/badge.svg)](https://github.com/dsisnero/uniffi-bindgen-crystal/actions/workflows/ci.yml)
[![Release](https://github.com/dsisnero/uniffi-bindgen-crystal/actions/workflows/release.yml/badge.svg)](https://github.com/dsisnero/uniffi-bindgen-crystal/actions/workflows/release.yml)

Crystal bindings generator for [UniFFI](https://mozilla.github.io/uniffi-rs/)
0.33.

Point it at a library built with UniFFI and it writes one Crystal file per
namespace plus a shared runtime. The generated code calls the scaffolding
through its C ABI with `lib`/`fun` declarations, so there is no C in between:
link the Rust library and `require` the generated file.

- **Complete:** every upstream fixture in `spec/` generates, compiles and runs:
  primitives, strings and bytes, records, enums, errors, objects, callback
  interfaces, traits in both directions, async functions and async foreign
  calls, custom types (local, external and remote) and UDL + proc-macro
  interfaces in the same binary.
- **Idiomatic Crystal:** records become `struct`s with value semantics, flat
  enums become Crystal `enum`s, data-carrying enums become `abstract class` +
  variant classes, Rust errors become exceptions, and objects are classes with
  GC-driven `close`.
- **Self-contained:** an output directory includes `uniffi_runtime.cr` and
  compiles on its own. Set `standalone = false` to share one runtime shard
  across generated crates instead.

## Install

Minimum Rust version: stable (the generator is built with the workspace
toolchain). Crystal 1.22.3 or newer is required to compile the bindings.

or, once a release is tagged:

```sh
cargo install --git https://github.com/dsisnero/uniffi-bindgen-crystal --tag v0.1.0+v0.33.0
```

or from a checkout:

```sh
cargo install --path bindgen --locked
```

| uniffi-bindgen-crystal | UniFFI | Crystal |
| --- | --- | --- |
| 0.1 | 0.33.0 | 1.22.3+ |

A UniFFI minor version can change the FFI, so use the generator release that
targets the `uniffi` version of the Rust library. A library built with another
version fails at load time with a contract-version or checksum error.

## Use

```sh
cargo build --release
uniffi-bindgen-crystal generate target/release/libmylib.so --out-dir src/bindings
```

The positional form works too, and `SOURCE` may be a compiled library, a `.udl`
file, or `src:<crate>` to generate from Rust sources:

```sh
uniffi-bindgen-crystal generate target/release/libmylib.so src/bindings
uniffi-bindgen-crystal generate src:mylib src/bindings
```

Then require the file for the namespace and call the generated module:

```crystal
require "./bindings/mylib"

puts Mylib.add(2_u64, 3_u64)
```

Useful flags:

- `--library <PATH>` / `--out-dir <DIR>` — upstream-style aliases for the
  positionals.
- `--crate <NAME>` — generate a single crate/namespace from a multi-crate
  library.
- `--config <PATH>` — `[bindings.crystal]` overrides (see below).
- `inspect <SOURCE>` — print the general IR instead of writing files.

## Generated files

| File | Contents |
| --- | --- |
| `uniffi_runtime.cr` | ABI structs, call-status constants, runtime errors (omitted with `standalone = false`) |
| `lib_<namespace>.cr` | `@[Link(...)]` and the `lib` block with every Rust FFI symbol |
| `<namespace>.cr` | public API, `FfiConverter` modules, contract/checksum checks |

## Linking

The generated `lib` block links the library named by `cdylib_name` (or the
library file passed to the generator). At runtime, Crystal needs to find the
compiled Rust library:

```sh
CRYSTAL_LIBRARY_PATH=target/release crystal run my_app.cr
# or
LD_LIBRARY_PATH=target/release crystal run my_app.cr    # Linux
DYLD_LIBRARY_PATH=target/release crystal run my_app.cr  # macOS
```

## Configuration

Settings live in `[bindings.crystal]` in `uniffi.toml`:

```toml
[bindings.crystal]
module_name = "MyLib"
standalone = false
omit_checksums = false
mutable_records = ["MutableRecord"]

[bindings.crystal.custom_types.Url]
type_name = "URI"
imports = ["uri"]
into_custom = "URI.parse({})"
from_custom = "{}.to_s"
```

Every option is documented in [docs/CONFIGURATION.md](docs/CONFIGURATION.md):
`module_name`, `cdylib_name`, `omit_checksums`, `standalone`, `mutable_records`
and `custom_types` (`type_name`, `into_custom`, `from_custom`, `imports`).

### Sharing the runtime shard

By default each output directory carries its own runtime, so generated crates
can be vendored independently. To share one runtime, set `standalone = false`:

```toml
[bindings.crystal]
standalone = false
```

Generated files then emit `require "uniffi-bindgen-crystal"`; add this
repository as a shard dependency:

```yaml
dependencies:
  uniffi-bindgen-crystal:
    github: dsisnero/uniffi-bindgen-crystal
```

## Benchmarks

Converter and call-path micro-benchmarks (run after `scripts/generate.sh`):

```sh
CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal run --release benchmarks/converters.cr
```

Typical local numbers (Apple silicon, release build): numeric call ~12.5M ops/s,
string round-trip ~1.5M ops/s, rich enum ~600K ops/s, flat enum call ~1.25M
ops/s, object method ~1.3M ops/s, large mixed record ~37K ops/s. Composed
buffered types lower directly into Rust memory; see
[plans/inventory/codegen.md](plans/inventory/codegen.md) for before/after
measurements.

## Documentation

- [docs/CONFIGURATION.md](docs/CONFIGURATION.md) — all generator and CLI options.
- [docs/RELEASE.md](docs/RELEASE.md) — versioning and release process.
- [docs/crystal_c_bindings.md](docs/crystal_c_bindings.md) — Crystal ↔ C
  callbacks, `Proc` vs function pointers and the foreign-future implementation.
- [docs/resuming.md](docs/resuming.md) — cold-start workflow.
- [plans/parity.md](plans/parity.md) — live upstream parity status.
- [CHANGELOG.md](CHANGELOG.md) — release notes.

## Development

```sh
scripts/generate.sh   # build fixtures + regenerate spec/generated
scripts/spec.sh       # run the Crystal specs against the fixtures
scripts/check.sh      # cargo fmt/test/clippy + crystal format/spec
```

The test suite is 159 Crystal specs across 23 spec files, backed by 25 Rust
fixture crates (including upstream `coverall`, `ext-types`, `error-types`,
`time` and `trait-methods`), 14 Rust unit tests and 7 generation smoke tests.

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and [AGENTS.md](AGENTS.md). This project
follows the [Contributor Covenant](CODE_OF_CONDUCT.md).

## Used by

- [cedarling](https://github.com/dsisnero/cedarling) — Crystal bindings for the
  Cedarling policy decision point (objects, batch authz, logs, UDL-free
  proc-macro interface with external custom types).

## License

[MIT](LICENSE)
