require "./spec_helper"

class KeywordsTraitImpl
  include KeywordsRust::Continue

  def return_(v : KeywordsRust::Return) : KeywordsRust::Return
    v
  end

  def continue : KeywordsRust::Continue?
    nil
  end

  def break_(v : KeywordsRust::Break?) : Hash(UInt8, KeywordsRust::Break)
    {} of UInt8 => KeywordsRust::Break
  end

  def while_(v : Array(KeywordsRust::While)) : KeywordsRust::While
    v.first
  end

  def yield_(v : Hash(UInt8, Array(KeywordsRust::Yield))) : Hash(UInt8, Array(KeywordsRust::Yield))?
    v
  end
end

describe "keywords fixture" do
  it "escapes function and argument names" do
    KeywordsRust.if_(1_u8)
  end

  it "escapes record fields and supports value semantics" do
    value = KeywordsRust::Return.new(yield_: 1_u8, async: nil, bool: true)
    value.yield_.should eq 1_u8
    value.async.should be_nil
    value.bool.should be_true
    value.should eq KeywordsRust::Return.new(yield_: 1_u8, async: nil, bool: true)
  end

  it "escapes enum variant and field names" do
    value = KeywordsRust::Async::As.new(async: 2_u8, bool: false)
    value.async.should eq 2_u8
    KeywordsRust::Yield::Async.should be_a(KeywordsRust::Yield)
  end

  it "escapes error variant fields" do
    inner = KeywordsRust::Return.new(yield_: 1_u8, async: nil, bool: false)
    error = KeywordsRust::For::Return.new(inner)
    error.return_.should eq inner

    expect_raises(KeywordsRust::For::Return) do
      raise error
    end
  end

  it "round-trips a custom type whose name is a keyword" do
    value = KeywordsRust::For::Yield.new(async: 3_u8)
    KeywordsRust.get_else(value).should eq value
  end

  it "generates implementable modules for keyword-named traits" do
    KeywordsTraitImpl.new.should be_a(KeywordsRust::Continue)
  end
end
