# Micro-benchmarks for the generated converters and call path.
#
# Run after `scripts/generate.sh`:
#   CRYSTAL_LIBRARY_PATH=$PWD/target/debug crystal run benchmarks/converters.cr
require "../spec/generated/uniffi_arithmetic"
require "../spec/generated/uniffi_types"
require "../spec/generated/uniffi_objects"
require "../spec/generated/enum_types"

def bench(label : String, iterations : Int32, &block)
  1_000.times { block.call } # warmup
  started = Time.instant
  iterations.times { block.call }
  elapsed = (Time.instant - started).total_seconds
  puts "%-34s %10.0f ops/s   (%.3fs)" % {label, iterations / elapsed, elapsed}
end

bench("numeric call (add)", 200_000) do
  UniffiArithmetic.add(2_u64, 3_u64)
end

bench("string round-trip (greet)", 100_000) do
  UniffiArithmetic.greet("benchmark")
end

bench("rich enum round-trip", 100_000) do
  UniffiTypes.echo_rich(UniffiTypes::RichEnum::Pair.new(a: "a", b: 2_u32))
end

bench("large record round-trip", 50_000) do
  UniffiTypes.roundtrip_all(UniffiTypes.make_all)
end

bench("object method (increment)", 100_000) do
  counter = UniffiObjects::Counter.new(0_u64)
  counter.increment
  counter.close
end

bench("flat enum call (get_animal)", 100_000) do
  EnumTypes.get_animal(EnumTypes::Animal::Dog)
end
