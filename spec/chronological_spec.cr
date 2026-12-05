require "./spec_helper"

describe "chronological fixture" do
  it "adds a duration to a timestamp" do
    result = Chronological.add(
      Time.unix(100) + 1000.nanoseconds,
      Time::Span.new(nanoseconds: 1_000_001_000)
    )
    result.should eq(Time.unix(101) + 2000.nanoseconds)
  end

  it "subtracts timestamps into a duration" do
    Chronological.diff(
      Time.unix(101) + 2000.nanoseconds,
      Time.unix(100) + 1000.nanoseconds
    ).should eq Time::Span.new(nanoseconds: 1_000_001_000)
  end

  it "handles pre-epoch timestamps" do
    pre_epoch = Time.parse("1955-11-05T00:06:00.283001", "%FT%T.%N", Time::Location::UTC)
    result = Chronological.add(pre_epoch, Time::Span.new(nanoseconds: 1_000_001_000))
    result.should eq Time.parse("1955-11-05T00:06:01.283002", "%FT%T.%N", Time::Location::UTC)
  end

  it "lifts the pre-epoch timestamp exactly" do
    # UNIX_EPOCH - 1.001s
    Chronological.get_pre_epoch_timestamp.should eq(
      Time.unix(-2) + 999_000_000.nanoseconds
    )
  end

  it "propagates time difference errors" do
    expect_raises(Chronological::ChronologicalError::TimeDiffError) do
      Chronological.diff(Time.unix(100), Time.unix(101))
    end
  end

  it "returns UTC now between the surrounding readings" do
    before = Time.utc
    value = Chronological.now
    after = Time.utc
    value.location.should eq Time::Location::UTC
    (value >= before).should be_true
    (value <= after).should be_true
  end

  it "supports optional timestamp and duration arguments" do
    Chronological.optional(Chronological.now, Time::Span.zero).should be_true
    Chronological.optional(nil, Time::Span.zero).should be_false
    Chronological.optional(Chronological.now, nil).should be_false
  end

  it "computes seconds before the Unix epoch" do
    Chronological.get_seconds_before_unix_epoch(
      Time.parse("1955-11-05T00:06:00", "%FT%T", Time::Location::UTC)
    ).should eq 446_774_040_u64
  end

  it "builds timestamps before the Unix epoch" do
    Chronological.set_seconds_before_unix_epoch(1_u64).should eq(Time.unix(-1))
    Chronological.set_seconds_before_unix_epoch(0_u64).should eq(Time.unix(0))
  end

  it "formats timestamps through Rust" do
    Chronological.to_string_timestamp(Time.unix(0)).should eq "1970-01-01T00:00:00.000000000Z"
    Chronological.to_string_timestamp(
      Time.parse("1955-11-05T00:06:00.283001", "%FT%T.%N", Time::Location::UTC)
    ).should eq "1955-11-05T00:06:00.283001000Z"
  end
end
