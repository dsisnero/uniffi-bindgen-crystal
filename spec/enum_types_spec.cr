require "./spec_helper"

describe "enum types fixture" do
  it "maps UDL and proc-macro flat enums" do
    EnumTypes::Animal::Dog.should_not eq EnumTypes::Animal::Cat
    EnumTypes::AnimalNoReprInt::Dog.should_not eq EnumTypes::AnimalNoReprInt::Cat
    EnumTypes::AnimalUInt::Dog.should_not eq EnumTypes::AnimalUInt::Cat
    EnumTypes::AnimalLargeUInt::Dog.should_not eq EnumTypes::AnimalLargeUInt::Cat
    EnumTypes::AnimalSignedInt::Dog.should_not eq EnumTypes::AnimalSignedInt::Wombat
  end

  it "uses function-level enum arguments and results" do
    EnumTypes.get_animal(nil).should eq EnumTypes::Animal::Dog
    EnumTypes.get_animal(EnumTypes::Animal::Cat).should eq EnumTypes::Animal::Cat
  end

  it "lifts data-carrying enums with object and record variants" do
    dog = EnumTypes.get_animal_enum(EnumTypes::Animal::Dog)
    dog.should be_a(EnumTypes::AnimalEnum::Dog)
    if dog.is_a?(EnumTypes::AnimalEnum::Dog)
      dog.e0.get_record.name.should eq "dog"
    end

    cat = EnumTypes.get_animal_enum(EnumTypes::Animal::Cat)
    cat.should be_a(EnumTypes::AnimalEnum::Cat)
    if cat.is_a?(EnumTypes::AnimalEnum::Cat)
      cat.e0.name.should eq "cat"
    end
  end

  it "keeps Eq on objects through enum variants" do
    first = EnumTypes.get_animal_enum(EnumTypes::Animal::Dog)
    second = EnumTypes.get_animal_enum(EnumTypes::Animal::Dog)
    if first.is_a?(EnumTypes::AnimalEnum::Dog) && second.is_a?(EnumTypes::AnimalEnum::Dog)
      first.e0.should eq second.e0
    else
      fail "expected two Dog variants"
    end
  end

  it "round-trips enums with boxed record variants" do
    empty = EnumTypes::EnumWithBoxedVariant::Empty.new
    EnumTypes.get_boxed_enum_value(empty).should eq "empty"

    boxed = EnumTypes.create_boxed_enum("boxed")
    boxed.should be_a(EnumTypes::EnumWithBoxedVariant::Boxed)
    EnumTypes.get_boxed_enum_value(boxed).should eq "boxed"
  end

  it "round-trips Box<T> at the API boundary" do
    content = EnumTypes::BoxedContent.new(value: "boxed-value")
    EnumTypes.roundtrip_boxed_record(content).should eq content
  end

  it "constructs enums with defaulted variant fields" do
    defaults = EnumTypes::NamedEnumWithDefaults::I.new
    defaults.d.should eq 0_u8
    defaults.e.should eq 1_u8

    value = EnumTypes::NamedEnumWithDefaults::I.new(d: 1_u8, e: 2_u8)
    value.d.should eq 1_u8
    value.e.should eq 2_u8
  end
end
