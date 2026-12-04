require "./spec_helper"

# Port of `uniffi-rs/examples/arithmetic/tests/bindings/test_arithmetic.kts`
# plus characterization specs for the String and Bytes wire formats.
describe "arithmetic fixture" do
  it "adds" do
    UniffiArithmetic.add(2_u64, 3_u64).should eq 5_u64
  end

  it "subtracts" do
    UniffiArithmetic.sub(5_u64, 3_u64).should eq 2_u64
  end

  it "divides" do
    UniffiArithmetic.div(10_u64, 2_u64).should eq 5_u64
  end

  it "compares" do
    UniffiArithmetic.equal(2_u64, 2_u64).should be_true
    UniffiArithmetic.equal(2_u64, 3_u64).should be_false
  end

  it "raises the declared error variant with its fields" do
    expect_raises(UniffiArithmetic::ArithmeticError::IntegerOverflow) do
      UniffiArithmetic.add(UInt64::MAX, 1_u64)
    end
  end

  it "lifts error fields" do
    error = expect_raises(UniffiArithmetic::ArithmeticError::IntegerOverflow) do
      UniffiArithmetic.sub(1_u64, 2_u64)
    end
    error.a.should eq 1_u64
    error.b.should eq 2_u64
  end

  it "raises a Rust panic as UniFFI::InternalError" do
    error = expect_raises(UniFFI::InternalError) do
      UniffiArithmetic.div(1_u64, 0_u64)
    end
    error.message.not_nil!.should contain("Can't divide by zero")
  end

  it "round-trips strings" do
    UniffiArithmetic.greet("Crystal").should eq "Hello, Crystal!"
  end

  it "round-trips unicode strings" do
    UniffiArithmetic.greet("héllo 🦀").should eq "Hello, héllo 🦀!"
  end

  it "round-trips bytes" do
    UniffiArithmetic.reverse_bytes(Bytes[1, 2, 3]).should eq Bytes[3, 2, 1]
  end

  it "round-trips empty bytes" do
    UniffiArithmetic.reverse_bytes(Bytes.empty).should eq Bytes.empty
  end
end
