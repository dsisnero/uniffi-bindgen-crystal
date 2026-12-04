require "./spec_helper"

class CoverallSpecGetters
  include Coverall::Getters

  def get_bool(v : Bool, arg2 : Bool) : Bool
    v ^ arg2
  end

  def get_string(v : String, arg2 : Bool) : String
    raise Coverall::CoverallError::TooManyHoles.new if v == "too-many-holes"
    raise ArgumentError.new("unexpected") if v == "unexpected-error"
    arg2 ? v.upcase : v
  end

  def get_option(v : String, arg2 : Bool) : String?
    case v
    when "os-error"
      raise Coverall::ComplexError::OsError.new(code: 100_i16, extended_code: 200_i16)
    when "unknown-error"
      raise Coverall::ComplexError::UnknownError.new
    end
    arg2 ? (v.empty? ? nil : v.upcase) : v
  end

  def get_list(v : Array(Int32), arg2 : Bool) : Array(Int32)
    arg2 ? v : [] of Int32
  end

  def get_nothing(v : String) : Nil
  end

  def round_trip_object(coveralls : Coverall::Coveralls) : Coverall::Coveralls
    coveralls
  end
end

class CoverallSpecNode
  include Coverall::NodeTrait

  getter parent : Coverall::NodeTrait?

  def initialize(@name : String, @parent : Coverall::NodeTrait? = nil)
  end

  def name : String
    @name
  end

  def set_parent(parent : Coverall::NodeTrait?) : Nil
    @parent = parent
  end

  def get_parent : Coverall::NodeTrait?
    @parent
  end

  def strong_count : UInt64
    1_u64
  end
end

describe "coverall fixture" do
  it "lifts dictionaries containing primitives, bytes and objects" do
    some = Coverall.create_some_dict
    some.text.should eq "text"
    some.maybe_text.should eq "maybe_text"
    some.some_bytes.should eq "some_bytes".to_slice
    some.a_bool.should be_true
    some.unsigned8.should eq 1_u8
    some.signed64.should eq Int64::MAX
    some.float32.should eq 1.2345_f32
    some.coveralls.should_not be_nil
    some.coveralls.not_nil!.get_name.should eq "some_dict"

    none = Coverall.create_none_dict
    none.coveralls.should be_nil
    none.maybe_text.should be_nil
  end

  it "tracks live objects" do
    before = Coverall.get_num_alive
    coveralls = Coverall::Coveralls.new("alive")
    Coverall.get_num_alive.should eq(before + 1)
    coveralls.close
    Coverall.get_num_alive.should eq before
  end

  it "maps data-carrying enums from UDL" do
    Coverall.get_maybe_simple_dict(0_i8).should be_a(Coverall::MaybeSimpleDict::Yeah)
    Coverall.get_maybe_simple_dict(1_i8).should be_a(Coverall::MaybeSimpleDict::Nah)
  end

  it "raises flat errors" do
    error = expect_raises(Coverall::CoverallFlatError::TooManyVariants) do
      Coverall.throw_flat_error
    end
    error.message.not_nil!.should contain "Too many variants: 99"
  end

  it "raises rich errors without variant data" do
    expect_raises(Coverall::CoverallRichErrorNoVariantData::TooManyPlainVariants) do
      Coverall.throw_rich_error_no_variant_data
    end
  end

  it "throws from object methods" do
    coveralls = Coverall::Coveralls.new("errors")
    coveralls.maybe_throw(false).should be_true
    expect_raises(Coverall::CoverallError::TooManyHoles) do
      coveralls.maybe_throw(true)
    end

    coveralls.maybe_throw_into(false).should be_true
    expect_raises(Coverall::CoverallError::TooManyHoles) do
      coveralls.maybe_throw_into(true)
    end
    coveralls.close
  end

  it "maps complex error variants" do
    coveralls = Coverall::Coveralls.new("complex")
    coveralls.maybe_throw_complex(0_i8).should be_true

    os_error = expect_raises(Coverall::ComplexError::OsError) do
      coveralls.maybe_throw_complex(1_i8)
    end
    os_error.code.should eq 10_i16
    os_error.extended_code.should eq 20_i16

    permission = expect_raises(Coverall::ComplexError::PermissionDenied) do
      coveralls.maybe_throw_complex(2_i8)
    end
    permission.reason.should eq "Forbidden"

    expect_raises(Coverall::ComplexError::UnknownError) do
      coveralls.maybe_throw_complex(3_i8)
    end
    coveralls.close
  end

  it "propagates panics as internal errors" do
    coveralls = Coverall::Coveralls.new("panic")
    error = expect_raises(UniFFI::InternalError) { coveralls.panic("boom") }
    error.message.not_nil!.should contain "boom"
    expect_raises(UniFFI::InternalError) { coveralls.fallible_panic("bang") }
    coveralls.close
  end

  it "supports Arc self semantics" do
    coveralls = Coverall::Coveralls.new("arc")
    coveralls.strong_count.should be >= 1_u64
    clone = coveralls.clone_me
    clone.get_name.should eq "arc"
    coveralls.take_other(clone)
    coveralls.get_other.not_nil!.get_name.should eq "arc"
    coveralls.close
    clone.close
  end

  it "round-trips dictionaries, bytes and empty structs" do
    coveralls = Coverall::Coveralls.new("roundtrip")
    coveralls.get_status("ok").should eq "status: ok"
    coveralls.get_dict("k", 1_u64).should eq({"k" => 1_u64})
    coveralls.get_dict2("k", 2_u64).should eq({"k" => 2_u64})
    coveralls.get_dict3(1_u32, 2_u64).should eq({1_u32 => 2_u64})
    coveralls.reverse(Bytes[1, 2, 3]).should eq Bytes[3, 2, 1]
    empty = Coverall::EmptyStruct.new
    coveralls.set_and_get_empty_struct(empty).should eq empty
    coveralls.close
  end

  it "records repairs as a sequence of dictionaries containing objects" do
    coveralls = Coverall::Coveralls.new("repairs")
    patch = Coverall::Patch.new(Coverall::Color::Green)
    coveralls.add_patch(patch)
    repairs = coveralls.get_repairs
    repairs.size.should eq 1
    repairs.first.patch.get_color.should eq Coverall::Color::Green
    coveralls.close
  end

  it "constructs objects with fallible constructors" do
    expect_raises(Coverall::CoverallError::TooManyHoles) { Coverall::FalliblePatch.new }
    expect_raises(Coverall::CoverallError::TooManyHoles) { Coverall::FalliblePatch.secondary }
  end

  it "calls Rust trait implementations" do
    getters = Coverall.make_rust_getters
    getters.get_bool(true, false).should be_true
    getters.get_bool(true, true).should be_false
    getters.get_string("hi", true).should eq "HI"
    getters.get_option("", true).should be_nil
    getters.get_list([1_i32, 2_i32], false).should be_empty

    coveralls = Coverall::Coveralls.new("rt")
    getters.round_trip_object(coveralls).get_name.should eq "rt"
  end

  it "passes Crystal trait implementations to Rust" do
    getters = CoverallSpecGetters.new
    Coverall.test_getters(getters)
    Coverall.test_round_trip_through_foreign(getters)
    Coverall.test_round_trip_through_rust(getters).get_bool(true, false).should be_true
  end

  it "round-trips trait objects through Rust" do
    nodes = Coverall.get_traits
    nodes.map(&.name).should eq ["node-1", "node-2"]
  end

  it "walks foreign trait implementations from Rust" do
    root = CoverallSpecNode.new("root")
    child = CoverallSpecNode.new("child", root)
    child.set_parent(root)
    Coverall.ancestor_names(child).should eq ["root"]
  end
end
