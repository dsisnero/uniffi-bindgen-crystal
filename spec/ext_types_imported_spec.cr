require "./spec_helper"

class SpecGuidCallback
  include ExtTypesCustom::GuidCallback

  def run(arg : Guid) : Guid
    Guid.new("crystal-#{arg.value}")
  end
end

class SpecUniffiOneUdlTrait
  include UniffiOneNs::UniffiOneUdlTrait

  def hello : String
    "crystal-udl-trait"
  end
end

describe "ext-types fixtures" do
  describe "external custom types" do
    it "returns the default Guid when lifted through a custom type" do
      ExtTypesCustom.get_guid.should eq Guid.new("NewGuid")
      ExtTypesCustom.get_guid(Guid.new("abc")).should eq Guid.new("abc")
    end

    it "surfaces custom-type lift errors as the declared error" do
      ExtTypesCustom.try_get_guid(Guid.new("abc")).should eq Guid.new("abc")
      expect_raises(ExtTypesCustom::GuidError) do
        ExtTypesCustom.try_get_guid(Guid.new(""))
      end
    end

    it "round-trips a record built from custom types" do
      helper = ExtTypesCustom.get_guid_helper
      helper.guid.should eq Guid.new("first-guid")
      helper.guids.should eq [Guid.new("second-guid"), Guid.new("third-guid")]
      helper.maybe_guid.should be_nil
      ExtTypesCustom.get_guid_helper(helper).should eq helper
    end

    it "wraps a custom type inside another custom type" do
      ExtTypesCustom.get_nested_guid(nil)
        .should eq ANestedGuid.new(Guid.new("ANestedGuid"))
      ExtTypesCustom.get_nested_guid(ANestedGuid.new(Guid.new("inner")))
        .should eq ANestedGuid.new(Guid.new("inner"))
    end

    it "uses proc-macro custom types" do
      ExtTypesCustom.get_ouid(nil).should eq Ouid.new("Ouid")
      ExtTypesCustom.get_ouid(Ouid.new("custom")).should eq Ouid.new("custom")
    end

    it "calls back into Crystal with custom-type arguments" do
      ExtTypesCustom.run_callback(SpecGuidCallback.new)
        .should eq Guid.new("crystal-callback-test-payload")
    end

    it "maps a remote custom type to a Crystal stdlib type" do
      url = URI.parse("https://crystal-lang.org/reference/")
      ExtTypesCustom.get_url(url).should eq url
      ExtTypesCustom.get_handle(Handle.new(7_i64)).should eq Handle.new(7_i64)
    end
  end

  describe "imported types" do
    it "builds the default combined type" do
      value = ImportedTypesLib.get_combined_type

      value.uoe.should eq UniffiOneNs::UniffiOneEnum::One
      value.uot.sval.should eq "hello"
      value.uots.map(&.sval).should eq ["first of many", "second of many"]
      value.maybe_uot.should be_nil

      value.guid.should eq Guid.new("a-guid")
      value.guids.should eq [Guid.new("b-guid"), Guid.new("c-guid")]
      value.maybe_guid.should be_nil

      value.url.should eq URI.parse("http://example.com/")
      value.urls.should be_empty
      value.maybe_url.should be_nil

      value.handle.should eq Handle.new(123_i64)
      value.handles.should eq [Handle.new(1_i64), Handle.new(2_i64), Handle.new(3_i64)]
      value.maybe_handle.should eq Handle.new(4_i64)
    end

    it "round-trips the combined type" do
      value = ImportedTypesLib.get_combined_type
      ImportedTypesLib.get_combined_type(value).should eq value
    end

    it "passes a remote Url value across crates" do
      url = URI.parse("https://crystal-lang.org/")
      ImportedTypesLib.get_url(url).should eq url
      ImportedTypesLib.get_urls([url, URI.parse("https://example.com/")])
        .should eq [url, URI.parse("https://example.com/")]
      ImportedTypesLib.get_maybe_url(url).should eq url
      ImportedTypesLib.get_maybe_url(nil).should be_nil
    end

    it "uses records, enums and interfaces defined in another namespace" do
      record = UniffiOneNs::UniffiOneType.new(sval: "external")
      ImportedTypesLib.get_uniffi_one_type(record).should eq record
      ImportedTypesLib.get_uniffi_one_types([record]).should eq [record]

      ImportedTypesLib.get_uniffi_one_enum(UniffiOneNs::UniffiOneEnum::Two)
        .should eq UniffiOneNs::UniffiOneEnum::Two

      proc_macro = UniffiOneNs::UniffiOneProcMacroType.new(sval: "proc-macro")
      ImportedTypesLib.get_uniffi_one_proc_macro_type(proc_macro).should eq proc_macro
    end

    it "returns an object defined in another namespace" do
      interface = ImportedTypesLib.get_uniffi_one_interface
      interface.increment.should eq 1
      interface.increment.should eq 2
      interface.close
    end

    it "passes an external custom type through another crate" do
      ImportedTypesLib.get_imported_guid(Guid.new("imported")).should eq Guid.new("imported")
      ImportedTypesLib.get_imported_handle(Handle.new(11_i64)).should eq Handle.new(11_i64)
      ImportedTypesLib.get_imported_ouid(Ouid.new("imported")).should eq Ouid.new("imported")
      ImportedTypesLib.get_nested_external_guid(nil)
        .should eq ANestedGuid.new(Guid.new("nested-external"))
    end

    it "accepts a Crystal implementation of an external UDL trait" do
      value = ImportedTypesLib.get_uniffi_one_udl_trait(SpecUniffiOneUdlTrait.new)
      value.should_not be_nil
      value.try(&.hello).should eq "crystal-udl-trait"
      ImportedTypesLib.get_uniffi_one_udl_trait(nil).should be_nil
    end
  end
end
