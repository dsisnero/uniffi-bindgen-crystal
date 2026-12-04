# Crystal runtime for [UniFFI](https://mozilla.github.io/uniffi-rs/) bindings.
#
# The bindings generator itself is a Rust binary (`bindgen/`). This shard ships
# the shared runtime that generated bindings are built against, plus the Crystal
# spec harness used to verify generated code against the Rust fixtures.
require "../runtime/uniffi_runtime"

module Uniffi::Bindgen::Crystal
  VERSION = "0.1.0"
end
