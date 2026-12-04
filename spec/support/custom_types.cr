# Crystal types wired to UniFFI custom types through `fixtures/custom/uniffi.toml`.
struct UserId
  getter raw : Int64

  def initialize(@raw : Int64)
  end
end

struct Name
  getter value : String

  def initialize(@value : String)
  end
end
