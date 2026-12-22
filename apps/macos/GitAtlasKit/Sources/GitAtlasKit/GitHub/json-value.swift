import Foundation

// A parsed JSON document that can cross concurrency boundaries. Reading is forgiving like the extension's asRecord and asString:
// the wrong kind of value reads as absent.
public enum JSON: Sendable, Equatable {
  case null
  case bool(Bool)
  case number(Double)
  case string(String)
  case array([JSON])
  case object([String: JSON])

  public init(data: Data) throws {
    self = JSON(any: try JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed]))
  }

  init(any: Any) {
    switch any {
    case let value as [String: Any]: self = .object(value.mapValues(JSON.init(any:)))
    case let value as [Any]: self = .array(value.map(JSON.init(any:)))
    case let value as String: self = .string(value)
    case let value as NSNumber:
      self = CFGetTypeID(value) == CFBooleanGetTypeID() ? .bool(value.boolValue) : .number(value.doubleValue)
    default: self = .null
    }
  }

  var any: Any {
    switch self {
    case .null: NSNull()
    case .bool(let value): value
    case .number(let value): value
    case .string(let value): value
    case .array(let value): value.map(\.any)
    case .object(let value): value.mapValues(\.any)
    }
  }

  func data() throws -> Data { try JSONSerialization.data(withJSONObject: any, options: [.fragmentsAllowed]) }

  public subscript(key: String) -> JSON {
    if case .object(let object) = self { return object[key] ?? .null }
    return .null
  }

  public var string: String? { if case .string(let value) = self { value } else { nil } }
  public var number: Double? { if case .number(let value) = self, value.isFinite { value } else { nil } }
  public var int: Int? { number.map(Int.init) }
  public var bool: Bool? { if case .bool(let value) = self { value } else { nil } }
  public var array: [JSON] { if case .array(let value) = self { value } else { [] } }
  public var isObject: Bool { if case .object = self { true } else { false } }
  public var isNull: Bool { if case .null = self { true } else { false } }
}
