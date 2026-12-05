require "./spec_helper"

describe "mutable records fixture" do
  it "allows assignment on records listed as mutable" do
    record = MutableRecords::MutableRecord.new(value: "initial")
    record.value = "updated"
    record.value.should eq "updated"
  end

  it "keeps records immutable by default" do
    record = MutableRecords::ImmutableRecord.new(value: "initial")
    record.value.should eq "initial"
    record.responds_to?(:value=).should be_false
  end
end
