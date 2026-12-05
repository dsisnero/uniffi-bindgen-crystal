require "./spec_helper"

class SpecExternalTrait
  include UniffiExtOne::ExternalTrait

  def label : String
    "crystal-external"
  end
end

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

  it "uses enums defined in another crate" do
    UniffiExtTwo.echo_external_kind(UniffiExtOne::ExternalKind::Alpha)
      .should eq UniffiExtOne::ExternalKind::Alpha
    UniffiExtTwo.external_kind_name(UniffiExtOne::ExternalKind::Beta).should eq "beta"
  end

  it "uses data-carrying enums defined in another crate" do
    value = UniffiExtOne::ExternalRich::Value.new(9_u64)
    UniffiExtTwo.echo_external_rich(value).should eq value

    pair = UniffiExtOne::ExternalRich::Pair.new(left: 1_u32, right: "x")
    UniffiExtTwo.echo_external_rich(pair).should eq pair
  end

  it "passes Crystal implementations of external traits to their owning crate" do
    UniffiExtTwo.external_trait_label(SpecExternalTrait.new).should eq "crystal-external"
  end

  it "round-trips a Rust external trait implementation through another crate" do
    trait = UniffiExtOne.make_external_trait
    trait.label.should eq "rust-external"
    UniffiExtTwo.external_trait_label(trait).should eq "rust-external"
    UniffiExtTwo.pass_external_trait(trait).label.should eq "rust-external"
    trait.close
  end
end
