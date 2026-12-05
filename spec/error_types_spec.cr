require "./spec_helper"

describe "error types fixture" do
  it "raises interface errors with chain and link methods" do
    error = expect_raises(ErrorTypes::ErrorInterface) do
      ErrorTypes.oops
    end
    error.chain.should eq ["because uniffi told me so", "oops"]
    error.link(0_u64).should eq "because uniffi told me so"
    error.link(10_u64).should be_nil
  end

  it "raises interface errors returned directly and wrapped in Arc" do
    expect_raises(ErrorTypes::ErrorInterface) { ErrorTypes.oops }
    expect_raises(ErrorTypes::ErrorInterface) { ErrorTypes.oops_nowrap }
  end

  it "returns error objects as values" do
    error = ErrorTypes.get_error("hello")
    error.chain.should eq ["hello"]
    error.link(0_u64).should eq "hello"
  end

  it "raises rich interface errors" do
    expect_raises(ErrorTypes::RichError) { ErrorTypes.throw_rich("rich") }
  end

  it "raises from fallible constructors and methods" do
    constructor_error = expect_raises(ErrorTypes::ErrorInterface) do
      ErrorTypes::TestInterface.fallible_new
    end
    constructor_error.chain.first.should eq "fallible_new"

    instance = ErrorTypes::TestInterface.new
    method_error = expect_raises(ErrorTypes::ErrorInterface) do
      instance.oops
    end
    method_error.chain.first.should eq "because the interface told me so"
  end

  it "raises trait-object errors" do
    error = expect_raises(ErrorTypes::ErrorTraitRef) { ErrorTypes.toops }
    error.msg.should eq "trait-oops"
  end

  it "raises object errors from async functions" do
    error = expect_raises(ErrorTypes::ErrorInterface) { ErrorTypes.aoops }
    error.chain.first.should eq "async-oops"
  end

  it "raises proc-macro object errors" do
    error = expect_raises(ErrorTypes::ProcErrorInterface) do
      ErrorTypes.throw_proc_error("proc")
    end
    error.to_s.should contain "proc"

    returned = ErrorTypes.return_proc_error("returned")
    returned.should be_a(ErrorTypes::ProcErrorInterface)
    returned.to_s.should contain "returned"
    returned.close
  end

  it "raises enum, tuple and custom error variants" do
    value = expect_raises(ErrorTypes::Error::Value) { ErrorTypes.oops_enum(1_u16) }
    value.value.should eq "value"

    int_value = expect_raises(ErrorTypes::Error::IntValue) { ErrorTypes.oops_enum(2_u16) }
    int_value.value.should eq 2_u16

    tuple = expect_raises(ErrorTypes::TupleError::Value) { ErrorTypes.oops_tuple(1_u16) }
    tuple.e0.should eq 1_u16

    custom = expect_raises(ErrorTypes::TupleError::Value) { ErrorTypes.oops_custom(5_u16) }
    custom.e0.should eq 5_u16
  end
end
