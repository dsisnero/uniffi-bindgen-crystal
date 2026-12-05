# Resuming work

1. **Read the state, not the history.** `plans/parity.md` → *Where we are* and
   *What's next* are authoritative for current state, prioritized tasks and
   gate results.
2. **Confirm the tree.** `git status`, `git log --oneline -5`.
3. **Run the gates before editing.** `scripts/check.sh`.
4. **Pick one feature.** Read the upstream module and its nearest upstream
   test/fixture first (`mozilla/uniffi-rs` @ `aba8ff34`, uniffi 0.33). Then add
   the failing Crystal spec, make it pass, and keep the plan entry current.
5. **Commit atomically** with `port: <feature>` once the gates are green.

Useful commands:

```bash
# Inspect the general IR for a fixture library
cargo run -p uniffi-bindgen-crystal -- inspect target/debug/libuniffi_arithmetic.dylib

# Regenerate + run only Crystal specs
scripts/generate.sh
CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec

# Run a single spec file
CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec spec/arithmetic_spec.cr
```

Cold-start check (expect a clean tree and 159 specs):

```bash
git status --short
git log --oneline -5
scripts/check.sh
```

Where things live:

- `bindgen/src/pipeline/` – IR helpers (names, type mapping, FFI type names).
- `bindgen/src/gen_crystal/` – renderers (lib file, namespace file, records,
  enums, converters, callables).
- `runtime/uniffi_runtime.cr` – hand-written Crystal runtime, embedded with
  `include_str!`.
- `fixtures/<name>/` – Rust crate and, when needed, extra characterization
  functions (marked as not upstream in the source);
  `fixtures/ext-types/` holds the multi-crate external-type fixtures.
- `benchmarks/converters.cr` – converter/call-path baseline (run after
  `scripts/generate.sh`).
- `docs/CONFIGURATION.md` – every `[bindings.crystal]` key and CLI flag.
- `docs/RELEASE.md` / `CHANGELOG.md` – versioning and release notes.
- `CONTRIBUTING.md` – contribution process and directory table.
- `docs/crystal_c_bindings.md` – Crystal ↔ C callback/function-pointer notes.
