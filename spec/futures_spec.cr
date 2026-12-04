require "./spec_helper"

describe "async functions fixture" do
  it "awaits a Rust future from a Crystal fiber" do
    UniffiFutures.async_add(2_u64, 3_u64).should eq 5_u64
  end

  it "lifts string arguments and results across a future" do
    UniffiFutures.async_greet("Crystal").should eq "Hello, Crystal!"
  end

  it "lifts primitive results" do
    UniffiFutures.async_double(21_u32).should eq 42_u32
  end

  it "propagates typed errors from a future" do
    UniffiFutures.async_maybe_fail(false).should eq 7_u64
    error = expect_raises(UniffiFutures::AsyncError::Failed) do
      UniffiFutures.async_maybe_fail(true)
    end
    error.message.should eq "boom"
  end

  it "waits for a future that completes on another thread" do
    UniffiFutures.async_say_after(20_u64, "slow").should eq "Hello, slow!"
  end

  it "runs concurrent futures from multiple fibers" do
    channel = Channel(String).new
    5.times do |index|
      spawn { channel.send(UniffiFutures.async_say_after(10_u64, "fiber#{index}")) }
    end
    results = Array.new(5) { channel.receive }
    results.should eq (0...5).map { |index| "Hello, fiber#{index}!" }
  end
end
