// The smallest useful stand-in for Swift's standard library.
public typealias IntegerLiteralType = Int32
public typealias BooleanLiteralType = Bool
public typealias _MaxBuiltinIntegerType = Builtin.IntLiteral
public typealias Void = ()
@_marker public protocol Copyable {}
@_marker public protocol Escapable {}
public protocol _ExpressibleByBuiltinIntegerLiteral { init(_builtinIntegerLiteral v: Builtin.IntLiteral) }
public protocol ExpressibleByIntegerLiteral { associatedtype IntegerLiteralType: _ExpressibleByBuiltinIntegerLiteral; init(integerLiteral v: IntegerLiteralType) }
public protocol _ExpressibleByBuiltinFloatLiteral { init(_builtinFloatLiteral v: Builtin.FPIEEE64) }
public protocol ExpressibleByFloatLiteral { associatedtype FloatLiteralType: _ExpressibleByBuiltinFloatLiteral; init(floatLiteral v: FloatLiteralType) }
public protocol _ExpressibleByBuiltinBooleanLiteral { init(_builtinBooleanLiteral v: Builtin.Int1) }
public protocol ExpressibleByBooleanLiteral { associatedtype BooleanLiteralType: _ExpressibleByBuiltinBooleanLiteral; init(booleanLiteral v: BooleanLiteralType) }
precedencegroup AssignmentPrecedence { assignment: true }
precedencegroup ComparisonPrecedence { higherThan: AssignmentPrecedence }
precedencegroup AdditionPrecedence { associativity: left higherThan: ComparisonPrecedence }
precedencegroup MultiplicationPrecedence { associativity: left higherThan: AdditionPrecedence }
infix operator <: ComparisonPrecedence
infix operator +: AdditionPrecedence
infix operator *: MultiplicationPrecedence
infix operator +=: AssignmentPrecedence
@frozen public struct Bool: _ExpressibleByBuiltinBooleanLiteral, ExpressibleByBooleanLiteral {
  public var _value: Builtin.Int1
  @_transparent public init(_ v: Builtin.Int1) { _value = v }
  @_transparent public init(_builtinBooleanLiteral v: Builtin.Int1) { _value = v }
  @_transparent public init(booleanLiteral v: Bool) { self = v }
}
@frozen public struct Int32: _ExpressibleByBuiltinIntegerLiteral, ExpressibleByIntegerLiteral {
  public var _value: Builtin.Int32
  @_transparent public init(_ v: Builtin.Int32) { _value = v }
  @_transparent public init(_builtinIntegerLiteral v: Builtin.IntLiteral) { _value = Builtin.s_to_s_checked_trunc_IntLiteral_Int32(v).0 }
  @_transparent public init(integerLiteral v: Int32) { self = v }
  @_transparent public static func + (a: Int32, b: Int32) -> Int32 { Int32(Builtin.add_Int32(a._value, b._value)) }
  @_transparent public static func * (a: Int32, b: Int32) -> Int32 { Int32(Builtin.mul_Int32(a._value, b._value)) }
  @_transparent public static func < (a: Int32, b: Int32) -> Bool { Bool(Builtin.cmp_slt_Int32(a._value, b._value)) }
  @_transparent public static func += (a: inout Int32, b: Int32) { a = a + b }
}
