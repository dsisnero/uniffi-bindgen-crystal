require "./spec_helper"

describe "large enum fixture" do
  it "generates recursive data-carrying enums" do
    number = LargeEnum::Value::I32.new(value: 7)
    text = LargeEnum::Value::String.new(value: "seven")

    collection = LargeEnum::Value::HeterogenousCollection.new(elements: [number, text])
    collection.elements.size.should eq 2
    collection.elements.first.should eq number

    entry = LargeEnum::MapEntry.new(key: text, value: number)
    map = LargeEnum::Value::Map.new(entries: [entry])
    map.entries.first.key.should eq text
  end

  it "generates variants with many fields" do
    object = LargeEnum::Value::U8.new(value: 1_u8)
    method = LargeEnum::Value::U16.new(value: 2_u16)
    args = LargeEnum::Value::U32.new(value: 3_u32)

    instruction = LargeEnum::Instruction::CallMethod1.new(
      object: object,
      method_name: method,
      args: args
    )
    instruction.object.should eq object
  end
end
