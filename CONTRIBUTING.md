# How to submit changes

Pull requests are welcome! Please read [AGENTS.md](AGENTS.md) first: it records
the source-of-truth pin, the non-negotiables and the Crystal codegen constraints
that every change has to respect.

# How to report issues/bugs?

Create an issue on GitHub with:

- the `uniffi-rs` version used to build the library,
- the Crystal version,
- the `uniffi.toml` (or the relevant `[bindings.crystal]` section),
- the generated file or a minimal fixture that reproduces the problem.

# Checkout the code

```bash
git clone https://github.com/dsisnero/uniffi-bindgen-crystal.git
cd uniffi-bindgen-crystal
```

Prerequisites:

- Rust stable with `rustfmt` and `clippy`,
- Crystal 1.22.3 or newer.

# Run the tests

```bash
scripts/generate.sh   # build the Rust fixtures and regenerate spec/generated
scripts/check.sh      # every gate: fmt, tests, clippy, generate, crystal format, specs
```

To iterate on a single area:

```bash
cargo test --workspace
scripts/generate.sh arithmetic
CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec spec/arithmetic_spec.cr
```

`cargo run -p uniffi-bindgen-crystal -- inspect target/debug/libuniffi_arithmetic.dylib`
prints the general IR when a generated file looks wrong.

# Adding a feature

1. Read the upstream module and its nearest test fixture in
   `mozilla/uniffi-rs` @ `aba8ff347b15c3630a136ed56b3405e04ae8d129` (0.33.0).
2. Add the Crystal spec that should fail (or extend an existing fixture).
3. Port the behavior, keeping the wire format exactly as `uniffi_core` defines
   it: big-endian, i32 length prefixes, 1-indexed enum discriminants, i8
   optional tags.
4. Update `plans/parity.md` (and `plans/inventory/` when the change affects the
   feature matrix or generated-file contract).
5. Run `scripts/check.sh` and commit atomically.

Commit messages follow the history: `port: <feature>`, `fix: ...`, `perf: ...`,
`test: ...`, `docs: ...`, `refactor: ...`, `release: ...`.

Unsupported constructs must fail loudly with an `anyhow::bail!` message rather
than generating broken Crystal.

# Directory structure

| Directory | Description |
| --- | --- |
| `bindgen/` | Rust CLI crate (`uniffi-bindgen-crystal`) on uniffi 0.33's IR pipeline |
| `bindgen/src/pipeline/` | IR helpers: naming, Crystal type mapping, FFI type names, custom types |
| `bindgen/src/gen_crystal/` | renderers: lib file, namespace file, records, enums, converters, callables |
| `runtime/uniffi_runtime.cr` | hand-written Crystal runtime, emitted into outputs |
| `src/` | Crystal shard entrypoint (`require`-able runtime) |
| `spec/` | Crystal specs against generated bindings from `fixtures/` |
| `spec/generated/` | regenerated bindings (not committed) |
| `fixtures/` | Rust crates that exercise the generator |
| `benchmarks/` | converter and call-path micro-benchmarks |
| `scripts/` | `generate.sh` and `check.sh` |
| `plans/` | parity status, fixtures and codegen inventory |
| `docs/` | configuration, release, resuming and Crystal/C interop notes |

# Documentation

- [README.md](README.md) — install, usage and generated files.
- [docs/CONFIGURATION.md](docs/CONFIGURATION.md) — every `[bindings.crystal]` key.
- [docs/RELEASE.md](docs/RELEASE.md) — versioning and release steps.
- [docs/resuming.md](docs/resuming.md) — cold-start workflow for agents and
  maintainers.
- [docs/crystal_c_bindings.md](docs/crystal_c_bindings.md) — Crystal ↔ C
  callbacks and function pointers.

# Code of conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md).
