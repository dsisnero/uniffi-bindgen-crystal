# Parity status

Live status for the Crystal bindings generator. Upstream source of truth:
`mozilla/uniffi-rs` @ `0.33.0` (`aba8ff34`).

## Where we are

**Focus:** callback interfaces are green end to end on the `callbacks` fixture.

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
- Not supported yet (generator bails): trait interfaces, async functions,
  custom types.
- Gates: `scripts/check.sh` (cargo fmt/test/clippy, generate, crystal format,
  `crystal spec`).

**Next up:** async functions (Phase 6): Rust futures bridged to Crystal
fibers with a thread-safe wakeup.

Evidence: `spec/arithmetic_spec.cr` (11), `spec/objects_spec.cr` (10),
`spec/types_spec.cr` (12) and `spec/callbacks_spec.cr` (5) pass.

## Gates

| Gate | Command | State |
| --- | --- | --- |
| Rust format | `cargo fmt --all -- --check` | green |
| Rust tests | `cargo test --workspace` | green |
| Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | green |
| Generate | `scripts/generate.sh` | green |
| Crystal format | `crystal tool format --check src spec` | green |
| Crystal specs | `CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal spec` | 38/38 green |

## Phase status

| Phase | Scope | State |
| --- | --- | --- |
| 1 | Scaffolding, IR pipeline, primitives, strings, bytes, errors | done |
| 2 | C ABI + runtime hardening, contract/checksum checks | done (folded into 1) |
| 3 | Records, enums, compounds, custom errors | done (types fixture) |
| 4 | Objects (`Arc<T>`), constructors, methods, GC lifecycle | done |
| 5 | Callback interfaces, foreign traits | callbacks done; foreign traits pending |
| 6 | Async functions / Rust futures | not started |
| 7 | Full fixture suite, packaging, CI matrix | partial (arithmetic, objects, types, callbacks) |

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
- `Config` currently supports `module_name`, `cdylib_name`, `omit_checksums`
  and simple `rename`; upstream generators expose more knobs.
- Non-trailing UDL defaults are emitted as required parameters (Crystal
  argument ordering rule).
