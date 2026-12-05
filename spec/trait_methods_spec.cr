require "./spec_helper"

describe "trait methods fixture" do
  it "implements Debug, Display, Eq, Hash and Ord for objects" do
    a = TraitMethodsBindings::TraitMethods.new("yo")
    b = TraitMethodsBindings::TraitMethods.new("yo")
    c = TraitMethodsBindings::TraitMethods.new("yoyo")

    a.to_s.should eq "TraitMethods(yo)"
    a.inspect.should eq %(TraitMethods { val: "yo" })
    a.should eq b
    a.should_not eq c
    a.hash.should eq b.hash
    (a < TraitMethodsBindings::TraitMethods.new("z")).should be_true

    a.close
    b.close
    c.close
  end

  it "implements the same traits for proc-macro objects" do
    a = TraitMethodsBindings::ProcTraitMethods.new("a")
    b = TraitMethodsBindings::ProcTraitMethods.new("b")

    a.to_s.should eq "ProcTraitMethods(a)"
    a.inspect.should eq %(ProcTraitMethods { val: "a" })
    (a < b).should be_true
    a.close
    b.close
  end

  it "uses Rust equality, hashing and ordering for records" do
    a = TraitMethodsBindings::TraitRecord.new(s: "yo", i: 2)
    b = TraitMethodsBindings::TraitRecord.new(s: "yo", i: 3)
    c = TraitMethodsBindings::TraitRecord.new(s: "hi", i: 2)

    # Rust's impl compares only `s`.
    a.should eq b
    a.should_not eq c
    a.hash.should eq b.hash
    {a => "value"}[b].should eq "value"
    (a < TraitMethodsBindings::TraitRecord.new(s: "z", i: 0)).should be_true
    a.inspect.should eq %(TraitRecord { s: "yo", i: 2 })
  end

  it "uses Rust traits for UDL records" do
    a = TraitMethodsBindings::UdlRecord.new(s: "yo", i: 2)
    b = TraitMethodsBindings::UdlRecord.new(s: "yo", i: 3)

    a.should eq b
    a.inspect.should eq %(UdlRecord { s: "yo", i: 2 })
    (a < TraitMethodsBindings::UdlRecord.new(s: "z", i: 0)).should be_true
  end

  it "uses Rust traits for data-carrying enums" do
    s1 = TraitMethodsBindings::TraitEnum::S.new("1")
    s2 = TraitMethodsBindings::TraitEnum::S.new("2")
    i1 = TraitMethodsBindings::TraitEnum::I.new(1_i8)

    s1.to_s.should eq %(TraitEnum::S("1"))
    s1.inspect.should eq %(S("1"))
    s1.should eq s2
    s1.should_not eq i1
    (s1 < i1).should be_true
  end

  it "uses Rust traits for UDL enums" do
    s1 = TraitMethodsBindings::UdlEnum::S.new("1")
    s2 = TraitMethodsBindings::UdlEnum::S.new("2")
    i1 = TraitMethodsBindings::UdlEnum::I.new(1_i8)

    s1.inspect.should eq %(S { s: "1" })
    s1.should eq s2
    s1.should_not eq i1
    (s1 < i1).should be_true
  end

  it "uses exported Display on flat errors" do
    error = TraitMethodsBindings::FlatError::NotFound.new
    error.to_s.should eq "error: not found"
  end
end
