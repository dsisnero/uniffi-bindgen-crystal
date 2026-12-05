require "./spec_helper"

describe "object error types fixture" do
  it "raises object errors with their Rust methods" do
    error = expect_raises(UniffiErrorObjects::ObjectError) do
      UniffiErrorObjects.fail_object("boom")
    end
    error.message.should eq "boom"
  end

  it "raises non-Arc object errors" do
    error = expect_raises(UniffiErrorObjects::ObjectError) do
      UniffiErrorObjects.fail_object_direct("direct")
    end
    error.message.should eq "direct"
  end

  it "releases the error object handle" do
    error = expect_raises(UniffiErrorObjects::ObjectError) do
      UniffiErrorObjects.fail_object("closable")
    end
    error.close
    error.closed?.should be_true
  end
end
