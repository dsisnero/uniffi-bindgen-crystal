# Build the Rust fixtures and regenerate all Crystal bindings used by the specs.
#
# Usage: scripts/generate.sh [fixture...]
set -euo pipefail

cd "$(dirname "$0")/.."

fixtures=("$@")
if [ ${#fixtures[@]} -eq 0 ]; then
  fixtures=(arithmetic objects types callbacks futures custom udl coverall ext-two async-callbacks time error-objects error-types trait-methods keywords enum-types type-limits large-enum struct-default-values mutable-records docstring ext-types-lib)
fi

rm -rf spec/generated
mkdir -p spec/generated

for fixture in "${fixtures[@]}"; do
  crate="uniffi-fixture-${fixture}"
  out="spec/generated"

  cargo build -q -p "$crate"

  lib="$(cargo metadata --format-version 1 --no-deps | python3 -c "
import json, sys
crate = '${crate}'
for pkg in json.load(sys.stdin)['packages']:
    if pkg['name'] != crate:
        continue
    for target in pkg['targets']:
        if 'cdylib' in target['crate_types']:
            print(target['name'])
            raise SystemExit
raise SystemExit('no cdylib target for ' + crate)
")"

  libfile="target/debug/lib${lib}.dylib"
  if [ ! -f "$libfile" ]; then
    libfile="target/debug/lib${lib}.so"
  fi
  cargo run -q -p uniffi-bindgen-crystal -- generate "$libfile" "$out"
  crystal tool format "$out" >/dev/null
  echo "generated $out"
done
