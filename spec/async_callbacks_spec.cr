require "./spec_helper"

class AsyncSpecAnswerer
  include UniffiAsyncCallbacks::AsyncAnswerer

  def answer(value : UInt32) : String
    sleep 5.milliseconds
    "crystal:#{value}"
  end

  def fail(message : String) : UInt32
    sleep 5.milliseconds
    raise UniffiAsyncCallbacks::AsyncCallbackError::Failed.new(message)
  end

  def nothing(value : UInt32) : Nil
    sleep 5.milliseconds
  end
end

class SlowAsyncAnswerer
  include UniffiAsyncCallbacks::AsyncAnswerer

  def answer(value : UInt32) : String
    "slow"
  end

  def fail(message : String) : UInt32
    0_u32
  end

  def nothing(value : UInt32) : Nil
    sleep 200.milliseconds
  end
end

class AsyncExplodingAnswerer
  include UniffiAsyncCallbacks::AsyncAnswerer

  def answer(value : UInt32) : String
    "unused"
  end

  def fail(message : String) : UInt32
    raise ArgumentError.new("unexpected async failure")
  end

  def nothing(value : UInt32) : Nil
  end
end

describe "async foreign calls fixture" do
  it "awaits an async Crystal implementation from Rust" do
    UniffiAsyncCallbacks.call_async_answerer(AsyncSpecAnswerer.new, 5_u32).should eq "crystal:5"
  end

  it "supports void async methods" do
    UniffiAsyncCallbacks.call_async_nothing(AsyncSpecAnswerer.new, 1_u32)
  end

  it "propagates expected errors from async Crystal implementations" do
    error = expect_raises(UniffiAsyncCallbacks::AsyncCallbackError::Failed) do
      UniffiAsyncCallbacks.call_async_failing(AsyncSpecAnswerer.new, "nope")
    end
    error.message.should eq "nope"
  end

  it "converts unexpected Crystal exceptions via the Rust From impl" do
    error = expect_raises(UniffiAsyncCallbacks::AsyncCallbackError::Failed) do
      UniffiAsyncCallbacks.call_async_failing(AsyncExplodingAnswerer.new, "ignored")
    end
    error.message.not_nil!.should contain "unexpected async failure"
  end

  it "calls async methods of Rust trait implementations" do
    answerer = UniffiAsyncCallbacks.make_rust_async_answerer
    answerer.answer(9_u32).should eq "rust:9"
    answerer.nothing(0_u32)

    error = expect_raises(UniffiAsyncCallbacks::AsyncCallbackError::Failed) do
      answerer.fail("rust-fail")
    end
    error.message.should eq "rust-fail"
  end

  it "runs concurrent async callbacks from multiple fibers" do
    channel = Channel(String).new
    5.times do |index|
      spawn { channel.send(UniffiAsyncCallbacks.call_async_answerer(AsyncSpecAnswerer.new, index.to_u32)) }
    end
    results = Array.new(5) { channel.receive }.sort
    results.should eq (0...5).map { |index| "crystal:#{index}" }
  end

  it "releases foreign-future state after completion" do
    UniffiAsyncCallbacks.call_async_answerer(AsyncSpecAnswerer.new, 1_u32)
    # A leaked state would keep growing; two extra calls must not raise.
    UniffiAsyncCallbacks.call_async_answerer(AsyncSpecAnswerer.new, 2_u32)
    UniffiAsyncCallbacks.call_async_answerer(AsyncSpecAnswerer.new, 3_u32)
  end

  it "handles cancellation of a foreign future" do
    baseline = UniFFI::ForeignFutures.instance.size
    started = Time.instant

    cancelled = UniffiAsyncCallbacks.cancel_nothing(SlowAsyncAnswerer.new, 200_u32)

    cancelled.should be_true
    (Time.instant - started).should be < 150.milliseconds
    UniFFI::ForeignFutures.instance.size.should eq baseline

    # The Crystal fiber keeps running; when it finishes, take() must find no
    # state and skip the completion callback.
    sleep 250.milliseconds
    UniFFI::ForeignFutures.instance.size.should eq baseline
  end
end
