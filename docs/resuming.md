# Resuming work

1. **Read the state, not the history.** `plans/parity.md` → *Where we are* is
   authoritative for focus, next step and gate state.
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

Where things live:

- `bindgen/src/pipeline/` – IR helpers (names, type mapping, FFI type names).
- `bindgen/src/gen_crystal/` – renderers (lib file, namespace file, records,
  enums, converters, callables).
- `runtime/uniffi_runtime.cr` – hand-written Crystal runtime, embedded with
  `include_str!`.
- `fixtures/<name>/` – Rust crate and, when needed, extra characterization
  functions (marked as not upstream in the source).
