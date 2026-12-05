# Full local gate: Rust checks, binding generation, Crystal format and specs.
set -euo pipefail

cd "$(dirname "$0")/.."

cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings

scripts/generate.sh

crystal tool format --check src spec
CRYSTAL_LIBRARY_PATH="$PWD/target/debug" crystal spec
