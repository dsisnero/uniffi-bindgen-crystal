require "./spec_helper"

describe "compound types fixture" do
  it "lifts every primitive and compound field" do
    value = UniffiTypes.make_all

    value.bool_field.should be_true
    value.u8_field.should eq 255_u8
    value.i8_field.should eq -128_i8
    value.u16_field.should eq 65535_u16
    value.i16_field.should eq -32768_i16
    value.u32_field.should eq UInt32::MAX
    value.i32_field.should eq Int32::MIN
    value.u64_field.should eq UInt64::MAX
    value.i64_field.should eq Int64::MIN
    value.f32_field.should eq 1.5_f32
    value.f64_field.should eq -2.25_f64
    value.string_field.should eq "héllo 🦀"
    value.bytes_field.should eq Bytes[0, 1, 2, 255]
    value.opt_string.should eq "optional"
    value.opt_nested.should eq UniffiTypes::Nested.new(value: 7_u32, label: "nested")
    value.list.should eq [1_u32, 2_u32, 3_u32]
    value.map.should eq({"one" => 1_u32, "two" => 2_u32})
    value.set.should eq Set{10_u32, 20_u32}
    value.nested.should eq UniffiTypes::Nested.new(value: 42_u32, label: "inner")
    value.flat.should eq UniffiTypes::FlatEnum::Beta
    value.rich.should eq UniffiTypes::RichEnum::Pair.new(a: "a", b: 2_u32)
  end

  it "lifts timestamps with nanosecond precision" do
    value = UniffiTypes.make_all
    value.timestamp.to_unix.should eq 1_700_000_000_i64
    value.timestamp.nanosecond.should eq 123_456_789
  end

  it "lifts durations" do
    value = UniffiTypes.make_all
    value.duration.total_seconds.should eq 3600.5
  end

  it "round-trips a record with every field type" do
    value = UniffiTypes.make_all
    UniffiTypes.roundtrip_all(value).should eq value
  end

  it "round-trips flat enums" do
    UniffiTypes::FlatEnum.each do |variant|
      UniffiTypes.echo_flat(variant).should eq variant
    end
  end

  it "round-trips rich enums for every variant" do
    variants = [
      UniffiTypes::RichEnum::Empty.new,
      UniffiTypes::RichEnum::Number.new(99_u64),
      UniffiTypes::RichEnum::Pair.new(a: "a", b: 2_u32),
    ]
    variants.each do |variant|
      UniffiTypes.echo_rich(variant).should eq variant
    end
  end

  it "round-trips optionals" do
    UniffiTypes.echo_optional(nil).should be_nil
    UniffiTypes.echo_optional("value").should eq "value"
    UniffiTypes.echo_optional("").should eq ""
    UniffiTypes.echo_optional_nested(nil).should be_nil
    nested = UniffiTypes::Nested.new(value: 3_u32, label: "n")
    UniffiTypes.echo_optional_nested(nested).should eq nested
  end

  it "round-trips sequences, including nested and empty ones" do
    UniffiTypes.echo_sequence([] of UInt32).should be_empty
    UniffiTypes.echo_sequence([1_u32, 2_u32, 3_u32]).should eq [1_u32, 2_u32, 3_u32]
    UniffiTypes.echo_nested_sequence([["a"], ["b", "c"]]).should eq [["a"], ["b", "c"]]
    UniffiTypes.echo_nested_sequence([] of Array(String)).should be_empty
  end

  it "round-trips maps and sets" do
    UniffiTypes.echo_map({} of String => UInt32).should be_empty
    UniffiTypes.echo_map({"k" => 1_u32}).should eq({"k" => 1_u32})
    UniffiTypes.echo_set(Set(UInt32).new).should be_empty
    UniffiTypes.echo_set(Set{1_u32, 2_u32}).should eq Set{1_u32, 2_u32}
  end

  it "round-trips timestamps and durations" do
    timestamp = Time.unix(1_700_000_000) + 123.nanoseconds
    UniffiTypes.echo_timestamp(timestamp).should eq timestamp
    UniffiTypes.echo_duration(Time::Span.new(seconds: 5_i64, nanoseconds: 1_i64)).should eq(
      Time::Span.new(seconds: 5_i64, nanoseconds: 1_i64)
    )
  end

  it "gives records value semantics" do
    a = UniffiTypes::Nested.new(value: 1_u32, label: "a")
    b = UniffiTypes::Nested.new(value: 1_u32, label: "a")
    c = UniffiTypes::Nested.new(value: 2_u32, label: "a")

    a.should eq b
    a.should_not eq c
    a.hash.should eq b.hash
  end

  it "gives enum variants value semantics" do
    a = UniffiTypes::RichEnum::Pair.new(a: "x", b: 1_u32)
    b = UniffiTypes::RichEnum::Pair.new(a: "x", b: 1_u32)
    c = UniffiTypes::RichEnum::Pair.new(a: "y", b: 1_u32)

    a.should eq b
    a.should_not eq c
    a.hash.should eq b.hash
  end
end
