# AGENTS.md

Guidance for agents working in this repository.

## What this repo is

`uniffi-bindgen-crystal` generates Crystal bindings for UniFFI components.

- `bindgen/` – Rust CLI crate (`uniffi-bindgen-crystal`), built on
  `uniffi_bindgen` 0.33's bindings IR pipeline.
- `runtime/uniffi_runtime.cr` – shared Crystal runtime emitted verbatim into
  every output directory.
- `src/` – Crystal shard entrypoint (re-exports the runtime).
- `spec/` – Crystal specs against generated bindings from `fixtures/`.
- `fixtures/` – Rust crates that exercise the generator (`fixtures/ext-types/`
  holds the multi-crate external-type fixtures).
- `benchmarks/` – converter and call-path micro-benchmarks.
- `docs/` – configuration, release, resuming and Crystal/C interop notes.
- `plans/` – implementation plan, parity status and inventory.
- `CHANGELOG.md` – release notes; update it with every user-visible change.

## How to resume

1. Read `plans/parity.md` → **Where we are** and **What's next** for current
   state, prioritized tasks and gate results.
2. `git status` and `git log --oneline -5` to confirm the working tree.
3. Run the gates before changing anything:

   ```bash
   scripts/check.sh
   ```

4. Pick the first unfinished item from `plans/parity.md` → **What's next**,
   port the upstream behavior and its tests, then update the plan entry, add a
   `CHANGELOG.md` bullet for user-visible changes, and commit atomically
   (`port: <feature>`).

## Documentation map

- `README.md` – install, usage, linking, generated-file overview.
- `docs/CONFIGURATION.md` – every `[bindings.crystal]` key and CLI flag.
- `docs/RELEASE.md` – versioning (`vX.Y.Z+vA.B.C`) and release steps.
- `CHANGELOG.md` – release notes, same shape as the sibling generators.
- `CONTRIBUTING.md` / `CODE_OF_CONDUCT.md` – contribution process.
- `docs/resuming.md` – cold-start workflow for agents and maintainers.
- `docs/crystal_c_bindings.md` – Crystal ↔ C callbacks and function pointers.

## Source of truth

- Upstream: <https://github.com/mozilla/uniffi-rs> pinned at **0.33.0**
  (commit `aba8ff347b15c3630a136ed56b3405e04ae8d129`).
- Reference generators for structure (not line-by-line porting):
  `NordSecurity/uniffi-bindgen-go`, `NordSecurity/uniffi-bindgen-cs`,
  `sorinirimies/uniffi-bindgen-zig`. They target uniffi 0.31/0.32, where
  `BindingGenerator` still existed; 0.33 removed it, so this generator uses
  `BindgenLoader` + the `general` pipeline directly.
- `uniffi-bindgen-kotlin-jni` (in tree at 0.33) is the closest example of a
  generator consuming the new pipeline.

## Non-negotiables

- Upstream behavior first; Crystal idiom second.
- Every supported feature needs a spec that would fail without it.
- Keep the wire format exactly as `uniffi_core` defines it: big-endian, i32
  length prefixes, 1-indexed enum discriminants, `i8` optional tags.
- Never generate code silently for unsupported features: bail with a clear
  `anyhow::bail!` message.

## Crystal codegen constraints discovered

- Crystal 1.22 crashes in codegen when a struct-returning call is passed
  directly as an argument to a `lib` function ("Module validation failed:
  Referring to an instruction in another function"). Generated code assigns
  lowered arguments to locals first; keep that pattern.
- `@[Extern]` structs are required in `lib` declarations; user-facing code may
  still hold them by value as long as the local-variable pattern is followed.
- `UniFFI::Foo` only works for constants/types; call methods as `UniFFI.foo`.
- Crystal requires defaulted parameters to be last, unlike UDL. Records and
  enum variants with non-trailing defaults use a named-only initializer
  (`*,`), and converters construct variants with named arguments.
- Enum variant classes can shadow generated types and Crystal built-ins
  (`For::Return`, `Value::String`, `Value::Bool`); qualify those field types
  (`Module::Type`, `::String`, `::Bool`). A namespace module that would collide
  with a generated type gets a `Bindings` suffix (`TraitMethodsBindings`).
- C function pointers that Rust hands us and we must store (foreign-future
  completers) are declared as `Void*` and reconstructed locally with
  `Proc(...).new(ptr, Pointer(Void).null)`. Crystal represents a C function
  pointer as a one-word `Proc` in callback signatures but as a two-word
  `{fn_ptr, closure_data}` `Proc` in Crystal method calls; forwarding the
  former as the latter hits Crystal 1.22 LLVM verification errors. This is the
  same pattern as `src/xml.cr` / win32 IOCP in the stdlib.

## Gates

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
scripts/generate.sh
crystal tool format --check src spec
CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec
```

`scripts/check.sh` runs all of them.
