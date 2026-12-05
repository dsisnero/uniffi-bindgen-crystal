#!/usr/bin/env bash
# Run the Crystal specs with the fixture libraries on the link and load paths.
#
# Usage: scripts/spec.sh [spec-file...]
set -euo pipefail

cd "$(dirname "$0")/.."

lib_dir="$PWD/target/debug"
export CRYSTAL_LIBRARY_PATH="$lib_dir"
export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}$lib_dir"
export DYLD_LIBRARY_PATH="${DYLD_LIBRARY_PATH:+$DYLD_LIBRARY_PATH:}$lib_dir"
exec crystal spec "$@"
