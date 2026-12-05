require "./spec_helper"

describe "type limits fixture" do
  it "round-trips signed integer bounds" do
    UniffiTypeLimits.take_i8(Int8::MIN).should eq Int8::MIN
    UniffiTypeLimits.take_i8(Int8::MAX).should eq Int8::MAX
    UniffiTypeLimits.take_i16(Int16::MIN).should eq Int16::MIN
    UniffiTypeLimits.take_i16(Int16::MAX).should eq Int16::MAX
    UniffiTypeLimits.take_i32(Int32::MIN).should eq Int32::MIN
    UniffiTypeLimits.take_i32(Int32::MAX).should eq Int32::MAX
    UniffiTypeLimits.take_i64(Int64::MIN).should eq Int64::MIN
    UniffiTypeLimits.take_i64(Int64::MAX).should eq Int64::MAX
  end

  it "round-trips unsigned integer bounds" do
    UniffiTypeLimits.take_u8(UInt8::MIN).should eq UInt8::MIN
    UniffiTypeLimits.take_u8(UInt8::MAX).should eq UInt8::MAX
    UniffiTypeLimits.take_u16(UInt16::MAX).should eq UInt16::MAX
    UniffiTypeLimits.take_u32(UInt32::MAX).should eq UInt32::MAX
    UniffiTypeLimits.take_u64(UInt64::MAX).should eq UInt64::MAX
  end

  it "round-trips floats including NaN and infinities" do
    UniffiTypeLimits.take_f32(1.5_f32).should eq 1.5_f32
    UniffiTypeLimits.take_f32(Float32::NAN).nan?.should be_true
    UniffiTypeLimits.take_f32(Float32::INFINITY).infinite?.should eq 1
    UniffiTypeLimits.take_f32(-Float32::INFINITY).infinite?.should eq -1

    UniffiTypeLimits.take_f64(-2.25_f64).should eq -2.25_f64
    UniffiTypeLimits.take_f64(Float64::NAN).nan?.should be_true
    UniffiTypeLimits.take_f64(Float64::INFINITY).infinite?.should eq 1
  end

  it "round-trips strings and bytes without corruption" do
    UniffiTypeLimits.take_string("").should eq ""
    UniffiTypeLimits.take_string("héllo 🦀 \u0000").should eq "héllo 🦀 \u0000"
    UniffiTypeLimits.take_bytes(Bytes.empty).should eq Bytes.empty
    UniffiTypeLimits.take_bytes(Bytes[0, 1, 127, 128, 255]).should eq Bytes[0, 1, 127, 128, 255]
  end
end
