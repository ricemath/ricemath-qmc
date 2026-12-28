import Foundation
import RiceMathQmc
import XCTest

/// Absolute path of the folder `swift/` of this package.
let packageRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()

/// Absolute path of the repository root.
let repositoryRoot: URL = packageRoot.deletingLastPathComponent()

enum ReplayError: Error {
    case unmapped(String)
    case badNumber(Double)
}

/// Read slot `index` as a whole number that the wire format keeps as a double.
func number(_ slots: [UInt64], _ index: Int) throws -> Int {
    let value = Double(bitPattern: slots[index])
    if value < 0 || value > 4_294_967_295.0 || value != value.rounded() {
        throw ReplayError.badNumber(value)
    }
    return Int(value)
}

func emitWords(_ words: [UInt64], _ values: inout [UInt64]) {
    values.append(contentsOf: words)
}

func emitFloats<T: BinaryFloatingPoint>(_ numbers: [T], _ values: inout [UInt64]) {
    for x in numbers { values.append(Double(x).bitPattern) }
}

func emitFraction(_ f: Fraction, _ values: inout [UInt64]) {
    values.append(contentsOf: [f.numLo, f.numHi, f.denLo, f.denHi])
}

func readText(_ url: URL) throws -> String {
    try String(contentsOf: url, encoding: .utf8)
}

/// Read a list of hexadecimal slots such as `3ff0,0`; a single `-` is an empty list.
func parseSlots(_ text: Slice<UnsafeBufferPointer<UInt8>>) -> [UInt64] {
    if text.count == 1 && text.first == 45 { return [] }
    var result: [UInt64] = []
    var current: UInt64 = 0
    for c in text {
        if c == 44 {
            result.append(current)
            current = 0
        } else {
            current = (current << 4) | UInt64(c <= 57 ? c - 48 : (c | 32) - 87)
        }
    }
    result.append(current)
    return result
}
