require "./spec_helper"

describe "struct default values fixture" do
  it "applies non-trailing null defaults through a named-only initializer" do
    bookmark = StructDefaultValues::Bookmark.new(
      position: 10,
      url: "https://example.com"
    )
    bookmark.guid.should be_nil
    bookmark.position.should eq 10
    bookmark.last_modified.should be_nil
    bookmark.url.should eq "https://example.com"
    bookmark.title.should be_nil
  end

  it "accepts every field explicitly" do
    bookmark = StructDefaultValues::Bookmark.new(
      guid: "guid",
      position: 1,
      last_modified: 2,
      url: "url",
      title: "title"
    )
    bookmark.guid.should eq "guid"
    bookmark.last_modified.should eq 2
    bookmark.title.should eq "title"
  end
end
