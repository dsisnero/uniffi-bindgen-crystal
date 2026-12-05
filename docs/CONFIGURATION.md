# Configuration options

All Crystal-specific settings live under `[bindings.crystal]` in `uniffi.toml`.

There are two sources of configuration, merged per namespace:

1. A file passed with `--config` (or `-c`). This file may either contain a
   `[bindings.crystal]` section or use upstream's global format
   (`[defaults]`, `[crates.*]`, `[crate-roots]`).
2. The crate's own `uniffi.toml`, embedded in the library metadata. Its
   `[bindings.crystal]` section is overlaid on top of the `--config` file.

Merge rules: `module_name` and `cdylib_name` are replaced when the crate sets
them, `omit_checksums` is OR-ed, `standalone` is AND-ed (an explicit `false`
wins), `custom_types` are merged by name and `mutable_records` are concatenated.

```bash
uniffi-bindgen-crystal generate \
  --library target/release/libmylib.so \
  --out-dir src/bindings \
  --config uniffi.toml
```

## `module_name`

Override the Crystal module name for a namespace. The `lib` declaration is
renamed to match (`Lib<ModuleName>`), and every reference is updated. File names
stay namespace-derived.

```toml
[bindings.crystal]
module_name = "MyModule"
```

Defaults to the namespace in UpperCamelCase (`my_crate` → `MyCrate`). If a
generated type would have the same name as the module (for example a record
`TraitMethods` in namespace `trait_methods`), the module gets a `Bindings`
suffix (`TraitMethodsBindings`) because Crystal cannot nest a constant inside a
module with its own name.

## `cdylib_name`

Override the library name used by `@[Link(...)]` in `lib_<namespace>.cr`.

```toml
[bindings.crystal]
cdylib_name = "mylib"
```

Defaults to the library file passed to the generator, falling back to the
namespace name with `-` replaced by `_`.

## `omit_checksums`

Skip API checksum verification. The contract-version check is still emitted.

```toml
[bindings.crystal]
omit_checksums = true
```

Useful while iterating on a library and its bindings at the same time. Bindings
built with this option do not fail when Rust signatures change.

## `standalone`

Controls whether the generated directory carries its own copy of the runtime.

```toml
[bindings.crystal]
standalone = false
```

- `true` (default): `uniffi_runtime.cr` is written next to the bindings and
  files `require "./uniffi_runtime"`.
- `false`: no runtime file is written; files `require "uniffi-bindgen-crystal"`
  so several generated crates can share the runtime shard. Add this repository
  as a shard dependency:

  ```yaml
  dependencies:
    uniffi-bindgen-crystal:
      github: dsisnero/uniffi-bindgen-crystal
  ```

When generating several namespaces at once, the runtime is emitted only when
every namespace is standalone.

## `mutable_records`

Records are immutable value types by default (`getter`). List the record names
that should get setters instead:

```toml
[bindings.crystal]
mutable_records = ["MutableRecord"]
```

A name matches either the current name (after any rename) or the original Rust
name, so both `mutable_records = ["Renamed"]` and
`mutable_records = ["orig_name"]` work. Lists from `--config` and the crate's
`uniffi.toml` are concatenated.

## `custom_types`

Crystal mappings for types declared `[Custom]` in UDL or with
`uniffi::custom_type!` / `uniffi::custom_newtype!`.

```toml
[bindings.crystal.custom_types.UserId]
type_name = "UserId"
into_custom = "UserId.new({})"
from_custom = "{}.raw"

[bindings.crystal.custom_types.Url]
type_name = "URI"
imports = ["uri"]
into_custom = "URI.parse({})"
from_custom = "{}.to_s"
```

Each entry supports:

- `type_name` (optional) — Crystal type exposed in signatures. Defaults to the
  builtin type (for example `String` for a custom type over `string`).
- `into_custom` (optional) — expression converting the builtin value into the
  custom type; `{}` is replaced with the builtin value. Used when lifting
  values from Rust.
- `from_custom` (optional) — expression converting the custom value into the
  builtin type; `{}` is replaced with the custom value. Used when lowering
  values to Rust.
- `imports` (optional) — `require` paths emitted at the top of every generated
  file that declares or uses the type. Use this for stdlib modules (`uri`,
  `json`, ...) or project files.

Both expressions default to `{}`, which leaves the value unchanged.

Unknown keys inside `[bindings.crystal]` (or inside a custom-type entry) are
reported as an error; a typo never silently resets the configuration.

### External and remote custom types

Custom types are looked up in the namespace that defines them, so a type used
from another crate keeps the mapping declared by its owner. For a remote custom
type, declare it with `uniffi::custom_type!(..., { remote, ... })` in the
defining crate and re-export it in the consumer with
`uniffi::use_remote_type!(defining_crate::Type)`. No extra Crystal
configuration is needed in the consumer.

Custom types used as error types must produce a Crystal `Exception` from
`into_custom`; this is checked at compile time by the generated
`lift_exception`.

## CLI options

| Option | Description |
| --- | --- |
| `SOURCE` (positional) | Library file, `.udl` file, or `src:<crate>` to generate from |
| `OUT_DIR` (positional) | Output directory |
| `--library <PATH>` | Library file, alternative to the `SOURCE` positional |
| `--out-dir <DIR>` | Output directory, alternative to the `OUT_DIR` positional |
| `--crate <NAME>` | Generate only one crate/namespace (dashes normalized; matches the Rust crate or namespace name) |
| `--config`, `-c <PATH>` | Configuration file (see above) |
| `--metadata-no-deps` | Exclude dependencies when running `cargo metadata` |
| `--features <FEATURES>`, `-f` | Features to enable when generating from Rust sources |
| `--all-features` | Enable all features |
| `--no-default-features` | Disable default features |
| `--target <TRIPLE>` | Target triple used for `cargo metadata` |

`uniffi-bindgen-crystal inspect <SOURCE>` prints the general IR instead of
generating files, which is useful when debugging metadata or type resolution.

## Not implemented

The following upstream options are not supported yet. A `[bindings.crystal]`
key the generator does not know is rejected with an error, so these cannot be
silently misconfigured:

- `rename` (type/field/variant/method renaming),
- `exclude` (omitting functions or types),
- `external_packages` (external types are resolved from metadata),
- `file_name` (generated file names stay namespace-derived).
