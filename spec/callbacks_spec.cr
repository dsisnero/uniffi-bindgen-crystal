require "./spec_helper"

class SpecAnswerer
  include UniffiCallbacks::Answerer

  def answer : String
    "crystal!"
  end

  def answer_or_fail : String
    raise UniffiCallbacks::CallbackError::Failed.new("expected failure")
  end

  def double(value : UInt32) : UInt32
    value * 2_u32
  end
end

class ExplodingAnswerer
  include UniffiCallbacks::Answerer

  def answer : String
    "unused"
  end

  def answer_or_fail : String
    raise ArgumentError.new("unexpected failure")
  end

  def double(value : UInt32) : UInt32
    0_u32
  end
end

class CrystalSim
  include UniffiCallbacks::SimCard

  def name : String
    "crystal!"
  end
end

describe "callback interfaces fixture" do
  it "calls a Crystal implementation from Rust" do
    UniffiCallbacks.call_answer(SpecAnswerer.new).should eq "crystal!"
  end

  it "lifts arguments passed to the callback" do
    UniffiCallbacks.call_double(SpecAnswerer.new, 21_u32).should eq 42_u32
  end

  it "propagates expected errors from Crystal back through Rust" do
    error = expect_raises(UniffiCallbacks::CallbackError::Failed) do
      UniffiCallbacks.call_answer_or_fail(SpecAnswerer.new)
    end
    error.message.should eq "expected failure"
  end

  it "converts unexpected Crystal exceptions via the Rust From impl" do
    error = expect_raises(UniffiCallbacks::CallbackError::Failed) do
      UniffiCallbacks.call_answer_or_fail(ExplodingAnswerer.new)
    end
    error.message.should contain "unexpected failure"
  end

  it "releases callback handles when Rust drops them" do
    UniffiCallbacks::AnswererCallback::HANDLES.size.should eq 0
    UniffiCallbacks.call_answer(SpecAnswerer.new)
    UniffiCallbacks::AnswererCallback::HANDLES.size.should eq 0
  end
end

describe "trait interfaces fixture" do
  it "calls Rust implementations of a foreign-implementable trait" do
    sim = UniffiCallbacks.get_sim_card
    sim.name.should eq "rusty!"
    sim.close
  end

  it "passes Crystal implementations to Rust" do
    UniffiCallbacks.call_sim_card(CrystalSim.new).should eq "crystal!"
  end

  it "releases trait handles when Rust drops them" do
    before = UniffiCallbacks::SimCardVtable::HANDLES.size
    UniffiCallbacks.call_sim_card(CrystalSim.new)
    UniffiCallbacks::SimCardVtable::HANDLES.size.should eq before
  end
end
