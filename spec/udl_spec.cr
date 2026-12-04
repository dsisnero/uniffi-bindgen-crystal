require "./spec_helper"

describe "UDL fixture" do
  it "generates bindings from a .udl interface" do
    UdlFixture.add(2_u32, 3_u32).should eq 5_u32
    UdlFixture.greet("Crystal").should eq "Hello, Crystal!"
  end

  it "lifts and lowers UDL dictionaries" do
    point = UdlFixture::Point.new(x: 1, y: 2)
    UdlFixture.shift(point, 3, 4).should eq UdlFixture::Point.new(x: 4, y: 6)
  end

  it "maps UDL enums to Crystal enums" do
    UdlFixture.opposite(UdlFixture::Direction::North).should eq UdlFixture::Direction::South
    UdlFixture.opposite(UdlFixture::Direction::East).should eq UdlFixture::Direction::West
  end

  it "raises UDL errors" do
    UdlFixture.divide(10_u32, 2_u32).should eq 5_u32
    expect_raises(UdlFixture::UdlError::DivideByZero) do
      UdlFixture.divide(1_u32, 0_u32)
    end
  end

  it "applies non-trailing UDL dictionary defaults via a named-only initializer" do
    defaults = UdlFixture.make_defaults(5_u32)
    defaults.label.should eq "default"
    defaults.count.should eq 5_u32
    UdlFixture::Defaults.new(count: 9_u32).should eq UdlFixture::Defaults.new(label: "default", count: 9_u32)
  end

  it "applies UDL default arguments" do
    UdlFixture.with_defaults("a").should eq "axx!"
    UdlFixture.with_defaults("a", 3_u32).should eq "axxx!"
    UdlFixture.with_defaults("a", 1_u32, "?").should eq "ax?"
  end
end
