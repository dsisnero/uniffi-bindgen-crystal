require "./spec_helper"

describe "objects fixture" do
  it "constructs and calls methods" do
    counter = UniffiObjects::Counter.new(10_u64)
    counter.increment.should eq 11_u64
    counter.add(5_u64).should eq 16_u64
    counter.value.should eq 16_u64
    counter.name.should eq "counter"
    counter.close
  end

  it "supports named constructors with string arguments" do
    counter = UniffiObjects::Counter.with_name("named", 100_u64)
    counter.name.should eq "named"
    counter.value.should eq 100_u64
    counter.close
  end

  it "passes objects as free-function arguments" do
    a = UniffiObjects::Counter.new(1_u64)
    b = UniffiObjects::Counter.new(2_u64)
    UniffiObjects.counter_sum(a, b).should eq 3_u64
    a.close
    b.close
  end

  it "shares state between aliases of the same object" do
    counter = UniffiObjects::Counter.new(1_u64)
    alias_counter = UniffiObjects.counter_alias(counter)
    alias_counter.increment
    counter.value.should eq 2_u64
    alias_counter.close
    counter.close
  end

  it "returns independent objects from methods" do
    counter = UniffiObjects::Counter.new(1_u64)
    copy = counter.clone_counter
    copy.increment
    counter.value.should eq 1_u64
    copy.value.should eq 2_u64
    counter.close
    copy.close
  end

  it "awaits async methods" do
    counter = UniffiObjects::Counter.new(11_u64)
    counter.async_value.should eq 11_u64
    counter.close
  end

  it "implements Display and Debug" do
    counter = UniffiObjects::Counter.new(7_u64)
    counter.to_s.should eq "Counter(counter, 7)"
    counter.inspect.should contain("value: 7")
    counter.close
  end

  it "releases the Rust reference on close" do
    before = UniffiObjects.counter_num_alive
    counter = UniffiObjects::Counter.new(0_u64)
    UniffiObjects.counter_num_alive.should eq(before + 1)
    counter.close
    UniffiObjects.counter_num_alive.should eq before
  end

  it "is idempotent on close" do
    counter = UniffiObjects::Counter.new(0_u64)
    counter.close
    counter.close
    counter.closed?.should be_true
  end

  it "refuses to use a closed object" do
    counter = UniffiObjects::Counter.new(0_u64)
    counter.close
    expect_raises(UniFFI::ObjectClosedError) do
      counter.value
    end
  end

  it "releases the reference from the GC finalizer" do
    before = UniffiObjects.counter_num_alive
    counter = UniffiObjects::Counter.new(0_u64)
    counter.value.should eq 0_u64
    counter = nil
    GC.collect

    # Crystal runs finalizers from a separate fiber.
    deadline = Time.instant + 2.seconds
    while UniffiObjects.counter_num_alive > before && Time.instant < deadline
      Fiber.yield
      sleep 1.millisecond
    end

    UniffiObjects.counter_num_alive.should eq before
  end
end
