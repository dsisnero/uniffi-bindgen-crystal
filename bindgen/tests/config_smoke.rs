//! End-to-end checks for `[bindings.crystal]` options.
//!
//! Each test runs the real generator against a built fixture library, so the
//! options are exercised through the same path as the CLI.

use std::path::{Path, PathBuf};
use std::process::Command;

use camino::{Utf8Path, Utf8PathBuf};
use tempfile::TempDir;
use uniffi_bindgen_crystal::cli::StandardArgs;
use uniffi_bindgen_crystal::generate_bindings_from_args;

struct Fixture {
    package: &'static str,
    /// cdylib name from the fixture's `[lib]` section.
    lib: &'static str,
}

const ARITHMETIC: Fixture = Fixture {
    package: "uniffi-fixture-arithmetic",
    lib: "uniffi_arithmetic",
};

const EXT_TWO: Fixture = Fixture {
    package: "uniffi-fixture-ext-two",
    lib: "uniffi_ext_two",
};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("bindgen crate lives in the workspace root")
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                workspace_root().join(path)
            }
        }
        None => workspace_root().join("target"),
    }
}

fn existing_library(fixture: &Fixture) -> Option<Utf8PathBuf> {
    let debug = target_dir().join("debug");
    ["dylib", "so"].iter().find_map(|extension| {
        let path = debug.join(format!("lib{}.{extension}", fixture.lib));
        Utf8PathBuf::from_path_buf(path)
            .ok()
            .filter(|path| path.exists())
    })
}

/// Locate the fixture cdylib, building it first when `cargo test` did not
/// produce one (it is not a test target, so a clean build may skip it).
fn fixture_library(fixture: &Fixture) -> Utf8PathBuf {
    if let Some(path) = existing_library(fixture) {
        return path;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(cargo)
        .args(["build", "-q", "-p", fixture.package])
        .current_dir(workspace_root())
        .status()
        .unwrap_or_else(|error| panic!("failed to run cargo for {}: {error}", fixture.package));
    assert!(
        status.success(),
        "cargo build -p {} failed",
        fixture.package
    );
    existing_library(fixture).unwrap_or_else(|| {
        panic!(
            "lib{}.dylib/.so not found after building {}",
            fixture.lib, fixture.package
        )
    })
}

fn utf8(path: &Path) -> &Utf8Path {
    Utf8Path::from_path(path).unwrap_or_else(|| panic!("non-UTF-8 path: {}", path.display()))
}

fn generate(fixture: &Fixture, config: Option<&str>) -> TempDir {
    generate_filtered(fixture, config, None)
}

fn generate_filtered(
    fixture: &Fixture,
    config: Option<&str>,
    crate_filter: Option<&str>,
) -> TempDir {
    let out_dir = TempDir::new().expect("temp dir");
    let config = config.map(|text| {
        let path = out_dir.path().join("uniffi.toml");
        std::fs::write(&path, text).expect("write config");
        Utf8PathBuf::from_path_buf(path).expect("config path is UTF-8")
    });
    let args = StandardArgs {
        source: Some(fixture_library(fixture)),
        crate_filter: crate_filter.map(str::to_string),
        config,
        ..StandardArgs::default()
    };
    generate_bindings_from_args(args, utf8(out_dir.path())).expect("generation failed");
    out_dir
}

fn read(out_dir: &TempDir, file: &str) -> String {
    let path = out_dir.path().join(file);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("reading {}: {error}", path.display()))
}

#[test]
fn defaults_emit_contract_checks() {
    let out = generate(&ARITHMETIC, None);
    let lib = read(&out, "lib_uniffi_arithmetic.cr");
    assert!(
        lib.contains("@[Link(\"uniffi_arithmetic\")]"),
        "default link should come from the namespace:\n{lib}"
    );
    let namespace = read(&out, "uniffi_arithmetic.cr");
    assert!(namespace.contains("module UniffiArithmetic"));
    assert!(namespace.contains("def self.check_contract_version"));
    assert!(namespace.contains("def self.check_api_checksums"));
    assert!(namespace.contains("UniffiArithmetic.check_api_checksums"));
}

#[test]
fn module_name_renames_module_and_lib_binding() {
    let out = generate(
        &ARITHMETIC,
        Some("[bindings.crystal]\nmodule_name = \"CustomArith\"\n"),
    );
    let lib = read(&out, "lib_uniffi_arithmetic.cr");
    assert!(
        lib.contains("lib LibCustomArith"),
        "lib binding should follow module_name:\n{lib}"
    );
    let namespace = read(&out, "uniffi_arithmetic.cr");
    assert!(namespace.contains("module CustomArith"));
    assert!(namespace.contains("LibCustomArith."));
    assert!(!namespace.contains("module UniffiArithmetic"));
    // File names stay namespace-derived (upstream has a separate `file_name`).
    assert!(out.path().join("uniffi_arithmetic.cr").exists());
    // Emitted once at the end so checks run on require.
    assert!(namespace
        .trim_end()
        .ends_with("CustomArith.check_api_checksums"));
}

#[test]
fn cdylib_name_overrides_link() {
    let out = generate(
        &ARITHMETIC,
        Some("[bindings.crystal]\ncdylib_name = \"my_arith_lib\"\n"),
    );
    let lib = read(&out, "lib_uniffi_arithmetic.cr");
    assert!(
        lib.contains("@[Link(\"my_arith_lib\")]"),
        "cdylib_name should replace the Link name:\n{lib}"
    );
    assert!(!lib.contains("@[Link(\"uniffi_arithmetic\")]"));
}

#[test]
fn omit_checksums_drops_api_checksums() {
    let out = generate(
        &ARITHMETIC,
        Some("[bindings.crystal]\nomit_checksums = true\n"),
    );
    let namespace = read(&out, "uniffi_arithmetic.cr");
    assert!(namespace.contains("def self.check_contract_version"));
    assert!(
        !namespace.contains("check_api_checksums"),
        "omit_checksums must drop the function and its call:\n{namespace}"
    );
    assert!(namespace.contains("UniffiArithmetic.check_contract_version"));
}

#[test]
fn crate_filter_limits_generated_namespaces() {
    // `ext-two` depends on `ext-one`, so an unfiltered run emits both.
    let unfiltered = generate(&EXT_TWO, None);
    for file in [
        "lib_uniffi_ext_one.cr",
        "uniffi_ext_one.cr",
        "lib_uniffi_ext_two.cr",
        "uniffi_ext_two.cr",
    ] {
        assert!(
            unfiltered.path().join(file).exists(),
            "expected {file} without --crate"
        );
    }

    let filtered = generate_filtered(&EXT_TWO, None, Some("uniffi_ext_two"));
    for file in ["lib_uniffi_ext_two.cr", "uniffi_ext_two.cr"] {
        assert!(
            filtered.path().join(file).exists(),
            "expected {file} with --crate"
        );
    }
    for file in ["lib_uniffi_ext_one.cr", "uniffi_ext_one.cr"] {
        assert!(
            !filtered.path().join(file).exists(),
            "{file} should be filtered out"
        );
    }
}

#[test]
fn buffered_types_lower_in_place() {
    let out = generate(&ARITHMETIC, None);
    let namespace = read(&out, "uniffi_arithmetic.cr");
    assert!(
        namespace.contains("def lower_sized(size : Int32"),
        "the shared Ffi helper should be emitted"
    );
    assert!(
        namespace.contains("Ffi.lower_sized(allocation_size(value))"),
        "composed converters should size and lower directly"
    );
    assert!(
        namespace.contains("def allocation_size(value : String) : Int32"),
        "nested strings still need a size for parent buffers"
    );
    assert!(
        namespace.contains("Ffi.rustbuffer_from_bytes(value.to_slice)"),
        "top-level strings keep the single-copy path"
    );
}

#[test]
fn crate_filter_reports_unknown_names() {
    // A wrong filter must fail loudly instead of writing an empty directory.
    let out_dir = TempDir::new().expect("temp dir");
    let args = StandardArgs {
        source: Some(fixture_library(&ARITHMETIC)),
        crate_filter: Some("uniffi_nope".to_string()),
        ..StandardArgs::default()
    };
    let error = generate_bindings_from_args(args, utf8(out_dir.path()))
        .expect_err("unknown --crate must fail");
    let message = error.to_string();
    assert!(
        message.contains("no namespace matched --crate 'uniffi_nope'"),
        "unexpected error: {message}"
    );
    assert!(
        message.contains("uniffi_arithmetic"),
        "error should list available crates: {message}"
    );
}
