import CRiceMathQmc

/// The functions of the library are static members of this type.
public enum Qmc {}

/// The kind of a failed call.
public enum QmcErrorKind: Int32, Sendable {
    case invalidInput = 1
    case lengthMismatch = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}

/// The error of a failed native call.
public struct QmcError: Error, Sendable, CustomStringConvertible {
    /// The C code of the failed call.
    public let code: Int32
    /// The kind of the error.
    public let kind: QmcErrorKind
    /// The zero-based C argument that failed, or -1 when it is not known.
    public let argument: Int
    /// The name of the input that failed.
    public let field: String
    /// The reason, in words. It can be empty.
    public let reason: String
    /// Presence bits of the detail values: 1 expected, 2 found, 4 index, 8 expectedValue, 16 foundValue.
    public let set: UInt32
    public let expected: UInt64
    public let found: UInt64
    public let index: UInt64
    public let expectedValue: Double
    public let foundValue: Double

    public var description: String {
        let name = String(cString: rm_qmc_error_kind_name(code))
        return "\(name) (argument \(argument)): \(field) \(reason)"
    }
}

/// An exact fraction made of two 128-bit whole numbers, each in two unsigned halves.
public struct Fraction: Sendable, Equatable {
    public let numLo: UInt64
    public let numHi: UInt64
    public let denLo: UInt64
    public let denHi: UInt64

    init(_ c: rm_qmc_fraction) {
        numLo = c.num_lo
        numHi = c.num_hi
        denLo = c.den_lo
        denHi = c.den_hi
    }
}

private func text<T>(_ tuple: inout T) -> String {
    withUnsafeBytes(of: &tuple) { raw in
        let bytes = raw.prefix { $0 != 0 }
        return String(decoding: bytes, as: UTF8.self)
    }
}

func check(_ code: Int32, _ detail: rm_qmc_error_detail) throws {
    if code == 0 { return }
    var detail = detail
    let raw = rm_qmc_error_kind(code)
    let kind = QmcErrorKind(rawValue: raw) ?? .unknownError
    let argument = Int(code >> 8) - 1
    throw QmcError(
        code: code, kind: kind, argument: argument, field: text(&detail.field), reason: text(&detail.reason),
        set: detail.set, expected: detail.expected, found: detail.found, index: detail.index,
        expectedValue: detail.expected_value, foundValue: detail.found_value)
}

func checkCount(_ value: Int, _ name: String) throws {
    if value < 0 {
        throw QmcError(
            code: 1, kind: .invalidInput, argument: -1, field: name, reason: "must not be negative",
            set: 0, expected: 0, found: 0, index: 0, expectedValue: 0, foundValue: 0)
    }
}

func withBuffer<T, R>(_ array: [T], _ body: (UnsafePointer<T>) -> R) -> R {
    if array.isEmpty {
        let spare = UnsafeMutablePointer<T>.allocate(capacity: 1)
        defer { spare.deallocate() }
        return body(UnsafePointer(spare))
    }
    return array.withUnsafeBufferPointer { body($0.baseAddress!) }
}

func withMutableBuffer<T, R>(_ array: inout [T], _ body: (UnsafeMutablePointer<T>) -> R) -> R {
    if array.isEmpty {
        let spare = UnsafeMutablePointer<T>.allocate(capacity: 1)
        defer { spare.deallocate() }
        return body(spare)
    }
    return array.withUnsafeMutableBufferPointer { body($0.baseAddress!) }
}
