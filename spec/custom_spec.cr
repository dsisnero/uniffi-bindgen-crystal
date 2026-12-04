require "./spec_helper"

struct UserId
  getter raw : Int64

  def initialize(@raw : Int64)
  end
end

struct Name
  getter value : String

  def initialize(@value : String)
  end
end

describe "custom types fixture" do
  it "round-trips a custom primitive type" do
    UniffiCustom.echo_user_id(UserId.new(99_i64)).should eq UserId.new(99_i64)
  end

  it "lifts a custom type returned from Rust" do
    user = UniffiCustom.make_user
    user.id.should eq UserId.new(42_i64)
    user.name.should eq Name.new("ada")
  end

  it "round-trips custom types inside records" do
    user = UniffiCustom::User.new(id: UserId.new(7_i64), name: Name.new("grace"))
    UniffiCustom.echo_user(user).should eq user
  end

  it "round-trips optional custom types" do
    UniffiCustom.echo_optional_user_id(nil).should be_nil
    UniffiCustom.echo_optional_user_id(UserId.new(-1_i64)).should eq UserId.new(-1_i64)
  end
end
