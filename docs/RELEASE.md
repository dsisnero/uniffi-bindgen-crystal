# Release process

## Versioning

Tags use the form `vX.Y.Z+vA.B.C`:

- `X.Y.Z` is the version of this generator,
- `A.B.C` is the `uniffi-rs` version it targets.

The two parts move independently. A UniFFI minor upgrade can change the FFI, so
consumers should pick generator releases that target the same `uniffi-rs`
version across bindings. A breaking change to the generated Crystal API bumps
the generator minor version while the major version is 0.

| uniffi-bindgen-crystal | uniffi-rs | Crystal |
| --- | --- | --- |
| v0.1.0 | v0.33.0 | 1.22.3+ |

## Figure out the next version

- Upstream `uniffi-rs` changed? Set `A.B.C` to the new release and bump `X.Y.Z`
  to at least a minor version, because the FFI changed with it.
- Only generator changes? Bump `X.Y.Z`: minor for breaking changes to generated
  bindings, patch for everything else.

## Update the version

1. `Cargo.toml` → `[workspace.package] version` (the `bindgen` crate inherits
   it). Do not prefix it with `v`.
2. `shard.yml` → `version` (the runtime shard version).
3. `CHANGELOG.md` → move the `unreleased` heading to the release date:

   ```markdown
   ## v0.1.0+v0.33.0 — 2026-12-05
   ```

4. `README.md` → the compatibility table.
5. Refresh `Cargo.lock` by running any cargo command:

   ```bash
   cargo build
   ```

## Verify

Run the full gate on a clean tree:

```bash
scripts/check.sh
```

This covers `cargo fmt`, workspace tests, clippy, binding generation, Crystal
formatting and the Crystal specs (159 at the time of writing).

## Tag and publish

```bash
git add Cargo.toml Cargo.lock shard.yml CHANGELOG.md README.md
git commit -m "release: v0.1.0+v0.33.0"
git tag v0.1.0+v0.33.0
git push origin main
git push origin v0.1.0+v0.33.0
```

Pushing a `v*` tag runs `.github/workflows/release.yml`, which:

1. builds `uniffi-bindgen-crystal` in release mode on Linux (x86_64) and macOS
   (arm64),
2. packages the binary with `runtime/uniffi_runtime.cr`, `README.md` and
   `shard.yml`,
3. attaches `uniffi-bindgen-crystal-<target>.tar.gz` to the GitHub release.

Verify the artifacts on the release page, then announce the release.

## Manual release

If CI cannot publish, build and package locally:

```bash
cargo build --release --locked -p uniffi-bindgen-crystal
mkdir -p dist
cp target/release/uniffi-bindgen-crystal dist/
cp runtime/uniffi_runtime.cr README.md shard.yml dist/
tar -C dist -czf "uniffi-bindgen-crystal-$(uname -s)-$(uname -m).tar.gz" .
```

and attach the archive to the GitHub release by hand.
