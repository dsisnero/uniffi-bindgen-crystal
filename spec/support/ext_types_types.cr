# Crystal types wired to the external custom types configured in
# `fixtures/ext-types/custom-types/uniffi.toml`.
struct Guid
  getter value : String

  def initialize(@value : String)
  end
end

struct ANestedGuid
  getter value : Guid

  def initialize(@value : Guid)
  end
end

struct Ouid
  getter value : String

  def initialize(@value : String)
  end
end

struct Handle
  getter value : Int64

  def initialize(@value : Int64)
  end
end
