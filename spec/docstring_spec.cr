require "./spec_helper"

describe "docstring fixture" do
  source = File.read(File.join(__DIR__, "generated", "uniffi_docstring.cr"))

  it "renders namespace and function docstrings" do
    source.should contain "# <docstring-namespace>"
    source.should contain "# <docstring-function>"
    source.should contain "# <docstring-multiline-function>"
    source.should contain "# <second-line>"
  end

  it "renders docstrings on records, enums and variants" do
    source.should contain "# <docstring-record>"
    source.should contain "# <docstring-record-field>"
    source.should contain "# <docstring-enum>"
    source.should contain "# <docstring-enum-variant>"
    source.should contain "# <docstring-associated-enum>"
    source.should contain "# <docstring-associated-enum-variant>"
  end

  it "renders docstrings on errors and variants" do
    source.should contain "# <docstring-error>"
    source.should contain "# <docstring-error-variant>"
    source.should contain "# <docstring-associated-error>"
    source.should contain "# <docstring-associated-error-variant>"
  end

  it "renders docstrings on objects, constructors, methods and callbacks" do
    source.should contain "# <docstring-object>"
    source.should contain "# <docstring-primary-constructor>"
    source.should contain "# <docstring-alternate-constructor>"
    source.should contain "# <docstring-method>"
    source.should contain "# <docstring-callback>"
    source.should contain "# <docstring-callback-method>"
  end

  it "keeps comment delimiters inside docstrings harmless" do
    source.should contain "# <docstring-comment-open> contains a /* in the text"
    source.should contain "# <docstring-comment-close> contains a */ in the text"
  end
end
