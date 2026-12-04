require "./spec_helper"

describe "external types fixture" do
  it "returns objects defined in another crate" do
    object = UniffiExtTwo.make_external_object(5_u32)
    object.should be_a(UniffiExtOne::ExternalObject)
    object.value.should eq 5_u32
    UniffiExtTwo.external_object_value(object).should eq 5_u32
    object.close
  end

  it "accepts and returns records defined in another crate" do
    record = UniffiExtOne.make_external_record(7_u32)
    UniffiExtTwo.echo_external_record(record).should eq record
    UniffiExtTwo.external_record_label(record).should eq "record-7:7"
  end
end
